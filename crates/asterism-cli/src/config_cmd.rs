//! アプリなしで動く設定のコマンド（読む・書く・検証する・スキーマを出す）。

use asterism_adapter_config_fs::{
    context::ConfigContext,
    edit::set_value,
    load::load_snapshot,
    paths::ConfigPaths,
    profiles::{current_profile, list_profiles},
};
use asterism_kernel::layer::Layer;
use serde_json::Value;

use crate::{args::Scope, exit};

pub(crate) fn context(scope: &Scope) -> ConfigContext {
    ConfigContext {
        repo_name: scope.repo.as_ref().and_then(|r| r.file_name()).map(|n| n.to_string_lossy().into_owned()),
        repo_root: scope.repo.clone(),
        task: scope.task.clone(),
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
    let snapshot = load_snapshot(paths, &context(scope));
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
        Ok(_) => {
            println!("{}", file.display());
            // 書けても、型違い・知らないキーで読み込みに捨てられる値なら失敗にする（書いた値は残る。validate と同じ文を出す）
            let (ctx, rest) = check_context(paths, scope, key, layer);
            let hits = |path: &str, key: &str| is_under(path, key) || is_under(key, path);
            let ignored: Vec<_> = load_snapshot(paths, &ctx)
                .warnings
                .into_iter()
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
