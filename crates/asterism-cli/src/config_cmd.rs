//! アプリなしで動く設定のコマンド（読む・書く・検証する・スキーマを出す）。

use asterism_adapter_config_fs::{
    context::ConfigContext,
    edit::{array_len, set_value},
    load::load_snapshot,
    paths::ConfigPaths,
    profiles::{current_profile, list_profiles},
};
use asterism_config::{merge::CONCAT_PATHS, snapshot::ConfigSnapshot};
use asterism_kernel::layer::Layer;
use serde_json::Value;

use crate::{args::Scope, exit};

pub(crate) fn context(scope: &Scope) -> ConfigContext {
    // タスクの設定の置き場所は登録したプロジェクトの ID で決まる（フォルダ名ではない）。--task のタスクの ID の前半を使う
    let (project, task) = scope.task.as_deref().and_then(|t| t.split_once('/')).unzip();
    ConfigContext {
        repo_name: project.map(String::from),
        repo_root: scope.repo.clone(),
        task: task.map(String::from),
        agent: scope.agent.clone(),
        profile: scope.profile.clone(),
    }
}

/// --profile で名前を書いたのに、そのプロファイルが無いときは止める（打ち間違いで default の設定を読み書きしないように）
pub(crate) fn unknown_profile(paths: &ConfigPaths, scope: &Scope) -> Option<i32> {
    let name = scope.profile.as_deref()?;
    if list_profiles(paths).iter().any(|n| n == name) {
        return None;
    }
    eprintln!(
        "asterism: 設定プロファイル {name} が見つかりません（asterism config profile list で一覧を表示できます）"
    );
    Some(exit::USAGE)
}

/// `config get <key>`: 合成した後の値（JSON）。キーは `terminal.font_size` のように点でつなぐ。
pub fn get(paths: &ConfigPaths, key: &str, scope: &Scope) -> i32 {
    if let Some(code) = unknown_profile(paths, scope) {
        return code;
    }
    let mut snapshot = load_snapshot(paths, &context(scope));
    // 承認ルールは合成した値ではなく、階層ごとに別に持っている（弱い階層から順に並べて出す）
    snapshot.config.approval.rules = snapshot.rules.into_iter().map(|r| r.rule).collect();
    let config = serde_json::to_value(&snapshot.config).unwrap_or_default();
    // 配列の要素は番号で引く（`hooks.on.0`）
    match key.split('.').try_fold(&config, |v, k| v.get(k).or_else(|| v.get(k.parse::<usize>().ok()?))) {
        Some(v) => {
            println!("{}", serde_json::to_string_pretty(v).unwrap_or_default());
            exit::OK
        }
        None => {
            eprintln!("asterism: 設定に {key} は存在しません");
            exit::FAILED
        }
    }
}

/// `config set <key> <value>`: その階層のファイルの 1 キーを書き換える（コメントと書式は残す）。
pub fn set(paths: &ConfigPaths, key: &str, value: Option<&Value>, layer: Layer, scope: &Scope) -> i32 {
    if let Some(code) = unknown_profile(paths, scope) {
        return code;
    }
    let Some(file) = paths.file_for(layer, &context(scope)) else {
        eprintln!(
            "asterism: 保存先のファイルを決められません（repo には --repo、task には --repo と --task が必要です）"
        );
        return exit::USAGE;
    };
    let parts: Vec<String> = key.split('.').map(String::from).collect();
    match set_value(&file, &parts, value, None) {
        Ok(written) => {
            println!("{}", file.display());
            // 末尾に足した `+` は、足した位置の番号に直して、番号で書いたときと同じに確かめる
            let appended = match parts.split_last() {
                Some((last, parents)) if last == "+" => array_len(&written, parents)
                    .and_then(|n| n.checked_sub(1))
                    .map(|i| format!("{}.{i}", parents.join("."))),
                _ => None,
            };
            let key = appended.as_deref().unwrap_or(key);
            // 書けても、型違い・知らないキーで読み込みに捨てられる値なら失敗にする（書いた値は残る。validate と同じ文を出す）
            let (ctx, rest) = check_context(paths, scope, key, layer);
            let snapshot = load_snapshot(paths, &ctx);
            // 警告は配列の要素を `a[0]` の形で書くので、キーの `a.0` もその形にして比べる（名前が数字の表のキーもあるので元の形も見る）
            let hits = |path: &str, key: &str| {
                [key.to_string(), indexed(&concat_index(key, layer, &snapshot))]
                    .iter()
                    .any(|k| is_under(path, k) || is_under(k, path))
            };
            let ignored: Vec<_> = snapshot
                .warnings
                .iter()
                .filter(|w| {
                    w.layer == Some(layer) && (hits(&w.path, key) || rest.as_deref().is_some_and(|r| hits(&w.path, r)))
                })
                .collect();
            for w in &ignored {
                eprintln!("asterism: {} は読み込みで無視されます: {}", w.path, w.message);
            }
            if ignored.is_empty() { exit::OK } else { exit::FAILED }
        }
        Err(e) => {
            eprintln!("asterism: {} に書き込めません: {e}", file.display());
            exit::FAILED
        }
    }
}

/// 書いた値を確かめる文脈。書いた階層より強いファイルは読まない（同じキーを上書きしていても、書いた値の警告を見逃さない）。
/// グローバルのファイルは書いたものに固定する（--repo を外すと、リポジトリの結び付けで別のプロファイルを読むため）。
/// エージェント別の上書き（`agents.profiles.<名前>.overrides.<キー>`）を書いたときだけ、そのエージェントの上書きを重ね、
/// 上書きの警告の形（`<キー>`）も返す（上書きの警告は上書きの外のキーの形で出る）
fn check_context(paths: &ConfigPaths, scope: &Scope, key: &str, layer: Layer) -> (ConfigContext, Option<String>) {
    let mut ctx = context(scope);
    ctx.profile = Some(current_profile(paths, &ctx));
    if layer < Layer::Task {
        ctx.task = None;
    }
    if layer < Layer::Repo {
        (ctx.repo_root, ctx.repo_name) = (None, None);
    }
    let parts: Vec<&str> = key.split('.').collect();
    let (agent, rest) = match parts.as_slice() {
        ["agents", "profiles", name, "overrides", rest @ ..] => (Some(name.to_string()), Some(rest.join("."))),
        _ => (None, None),
    };
    ctx.agent = agent;
    (ctx, rest.filter(|r| !r.is_empty()))
}

/// 警告の場所が、書いたキーそのものかその中か（`a.b` には `a.b`・`a.b.c`・`a.b[0]` が当たり、`a.bc` は当たらない）
fn is_under(path: &str, key: &str) -> bool {
    path.strip_prefix(key).is_some_and(|rest| rest.is_empty() || rest.starts_with(['.', '[']))
}

/// 全階層を連結する配列（`keybindings.bindings`）の警告は連結した後の番号で出るので、書いた階層のファイルの番号をそれに直す。
/// 弱い階層の要素は全部前に並ぶので、その数（読み込みで捨てた要素も含む）を足す
fn concat_index(key: &str, layer: Layer, snapshot: &ConfigSnapshot) -> String {
    for path in CONCAT_PATHS {
        let Some(rest) = key.strip_prefix(path).and_then(|r| r.strip_prefix('.')) else { continue };
        let (n, tail) = rest.split_once('.').map_or((rest, ""), |(n, t)| (n, t));
        let Ok(n) = n.parse::<usize>() else { continue };
        let element =
            |k: &str| k.strip_prefix(path).and_then(|r| r.strip_prefix('[')).is_some_and(|r| r.ends_with(']'));
        let kept = snapshot.provenance.iter().filter(|(k, l)| **l < layer && element(k)).count();
        let dropped =
            snapshot.warnings.iter().filter(|w| w.layer.is_some_and(|l| l < layer) && element(&w.path)).count();
        let tail = if tail.is_empty() { String::new() } else { format!(".{tail}") };
        return format!("{path}.{}{tail}", kept + dropped + n);
    }
    key.to_string()
}

/// `a.0.b` を警告の書き方の `a[0].b` にする
fn indexed(key: &str) -> String {
    let mut parts = key.split('.');
    let mut out = parts.next().unwrap_or_default().to_string();
    for p in parts {
        let number = !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit());
        out += &if number { format!("[{p}]") } else { format!(".{p}") };
    }
    out
}

/// `config validate`: 捨てた値（壊れた値・不明なキー）を出す。1 件でもあれば終了コード 1。
pub fn validate(paths: &ConfigPaths, scope: &Scope) -> i32 {
    if let Some(code) = unknown_profile(paths, scope) {
        return code;
    }
    let snapshot = load_snapshot(paths, &context(scope));
    for w in &snapshot.warnings {
        let layer = w.layer.map(|l| format!("{l:?}").to_lowercase()).unwrap_or_else(|| "-".into());
        println!("{layer}\t{}\t{}", w.path, w.message);
    }
    if snapshot.warnings.is_empty() {
        println!("問題はありません");
        exit::OK
    } else {
        exit::FAILED
    }
}

/// `config schema`: 設定の JSON Schema（エディタの補完用）。
pub fn schema() -> i32 {
    println!("{}", serde_json::to_string_pretty(&asterism_config::schema::config_schema()).unwrap_or_default());
    exit::OK
}
