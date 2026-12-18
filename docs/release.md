# リリースの作り方（自動更新つき）

Asterism の自動更新は、Tauri の updater（`tauri-plugin-updater`）で GitHub Releases の `latest.json` を見る。
起動時（メインのウィンドウ）と、設定の「新しい版を確かめる」・コマンド `app.checkUpdate` で確かめ、新しい版があれば
ダイアログで聞き、了承したら落として入れ替え、起動し直す。

**公開鍵と取りに行く先を設定していないビルドでは、updater を入れず、更新を確かめない（エラーにもしない）。**
判定は `src-tauri/src/updater.rs`（`plugins.updater` に空でない `pubkey` と 1 つ以上の `endpoints` があるか）。
ふだんの `cargo build`・`pnpm tauri dev` は設定を持たないので、更新を確かめない。

以下の `<owner>/<repo>` は、リリースを置く GitHub のリポジトリに読み替える。

## 1. 署名の鍵を作る（最初の 1 回だけ）

更新の成果物は minisign の鍵で署名し、アプリは公開鍵で確かめる（入れ替える前に、署名の合わないものを断る）。

```sh
cd ui
pnpm tauri signer generate -w ~/.tauri/asterism.key
```

- `~/.tauri/asterism.key`（秘密鍵）と `~/.tauri/asterism.key.pub`（公開鍵）ができる。パスワードを聞かれたら付ける
- **秘密鍵はリポジトリに入れない。** 無くすと、今までの版を入れた人へ更新を届けられなくなる（新しい鍵で署名したものは、古い公開鍵を持つアプリが断る）。パスワードマネージャーなどに控える
- 公開鍵は公開してよい（アプリに入れて配る）

## 2. updater の設定ファイルを作る

`src-tauri/tauri.updater.conf.json` を作る（リリースのビルドのときだけ `--config` で足す。基本の `tauri.conf.json` には入れない。
入れると、秘密鍵の無い checkout の `pnpm tauri build` が成果物の署名で落ちる）。

```json
{
  "$schema": "https://schema.tauri.app/config/2",
  "bundle": {
    "createUpdaterArtifacts": true
  },
  "plugins": {
    "updater": {
      "pubkey": "<~/.tauri/asterism.key.pub の中身>",
      "endpoints": ["https://github.com/<owner>/<repo>/releases/latest/download/latest.json"]
    }
  }
}
```

- このファイルは公開鍵と URL だけなので、コミットしてよい
- `releases/latest/download/` は、GitHub が「最新のリリース」（下書きとプレリリースを除く）の添付に転送する URL
- 推測: `"requireSignedVersion": true` を `plugins.updater` に足すと、署名に入った版と `latest.json` の版が違うものを断る（古い版への差し戻しを防ぐ）。ただし、署名に版を書き込む Tauri CLI で作った成果物でなければ全部断るので、使っている `@tauri-apps/cli` が対応しているかを確かめてから入れる

## 3. 版を上げる

`src-tauri/tauri.conf.json` の `version`（updater が比べる版）と、`Cargo.toml` の `[workspace.package] version` を同じ値に上げる。
updater は今の版より新しいものだけを入れる。

## 4. 署名つきの成果物を作る

```sh
export TAURI_SIGNING_PRIVATE_KEY="$HOME/.tauri/asterism.key"   # パスでも中身でもよい
export TAURI_SIGNING_PRIVATE_KEY_PASSWORD="<鍵のパスワード>"     # 付けなかったら空
cd ui
pnpm tauri build --target universal-apple-darwin \
  --config src-tauri/tauri.bundle.conf.json \
  --config src-tauri/tauri.updater.conf.json
```

- `--config` を自分で渡すと `ui/scripts/tauri.mjs` は CLI のサイドカーの設定（`tauri.bundle.conf.json`）を足さないので、上のように両方を渡す（後に書いたものが上書きする順で重ねる）
- `universal-apple-darwin` は Apple Silicon と Intel の両方で動く 1 つの .app を作る（`rustup target add aarch64-apple-darwin x86_64-apple-darwin` が要る）。片方だけでよければ `--target` を外す
  - 未確認: 同梱の CLI（サイドカー）を作る ui/scripts/prepare-cli-sidecar.mjs は 1 つの triple しか作らないので、universal では `asterism-x86_64-apple-darwin` が無くて落ちるかもしれない。最初のリリースで落ちたら、`--target` を外して手元の arch だけで作る
- できるもの（workspace の target の下）:
  - `target/universal-apple-darwin/release/bundle/macos/Asterism.app`
  - `target/universal-apple-darwin/release/bundle/macos/Asterism.app.tar.gz`（updater が落とすもの）
  - `target/universal-apple-darwin/release/bundle/macos/Asterism.app.tar.gz.sig`（その署名）
- Apple の署名・公証（notarize）はこれとは別。していない .app は、初めて開くときに Gatekeeper が止める（更新で入れ替えたものは、そのまま開ける）

## 5. latest.json を作る

```json
{
  "version": "0.2.0",
  "notes": "この版で変わったこと",
  "pub_date": "2026-12-19T00:00:00Z",
  "platforms": {
    "darwin-aarch64": {
      "signature": "<Asterism.app.tar.gz.sig の中身（1 行のまま）>",
      "url": "https://github.com/<owner>/<repo>/releases/download/v0.2.0/Asterism.app.tar.gz"
    },
    "darwin-x86_64": {
      "signature": "<同じ中身>",
      "url": "https://github.com/<owner>/<repo>/releases/download/v0.2.0/Asterism.app.tar.gz"
    }
  }
}
```

- `version` は手順 3 の版（先頭の `v` は付けても付けなくてもよい）。`notes` は更新のダイアログにそのまま出る
- universal で作ったなら、両方の platform に同じ tarball と署名を書く。arch ごとに作ったなら、それぞれのものを書く
- `signature` はファイルの URL ではなく中身

## 6. GitHub Releases に置く

```sh
dir=target/universal-apple-darwin/release/bundle/macos
gh release create v0.2.0 \
  "$dir/Asterism.app.tar.gz" "$dir/Asterism.app.tar.gz.sig" latest.json \
  --title "Asterism 0.2.0" --notes-file notes.md
```

- 配る用に .app を zip にした物（または dmg）も一緒に置くとよい（初めて入れる人向け。`bundle.targets` に `dmg` を足せば作れる）
- 下書き（`--draft`）やプレリリースは `releases/latest` に出ないので、アプリは見つけない。確かめてから公開する
- 置いた後、前の版のアプリで設定の「新しい版を確かめる」を押し、ダイアログが出ること・入れ替えて起動し直すことを確かめる
  - 起動し直した新しいアプリが、古いアプリの持つホームのロック（asterism.lock）を取れずに立ち上がらないことがありうる（未確認。古い側が終わる前に新しい側が起きた場合）。立ち上がらなければ手で開けば動く。起きるなら home_lock の取得を数秒待つように直す

## CI にする場合（GitHub Actions）

手順 4〜6 は [tauri-apps/tauri-action](https://github.com/tauri-apps/tauri-action) にまとめられる（タグを push したら作る、など）。

1. リポジトリの Secrets に `TAURI_SIGNING_PRIVATE_KEY`（秘密鍵の**中身**）と `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` を入れる
2. `src-tauri/tauri.updater.conf.json` をコミットしておく
3. ワークフローの例（`.github/workflows/release.yml`）:

```yaml
name: Release
on:
  push:
    tags: ['v*']
jobs:
  release:
    runs-on: macos-latest
    permissions:
      contents: write
    steps:
      - uses: actions/checkout@v4
      - uses: jdx/mise-action@v2
      - run: rustup target add aarch64-apple-darwin x86_64-apple-darwin
      - run: pnpm install --frozen-lockfile
        working-directory: ui
      - uses: tauri-apps/tauri-action@v0
        env:
          GITHUB_TOKEN: ${{ secrets.GITHUB_TOKEN }}
          TAURI_SIGNING_PRIVATE_KEY: ${{ secrets.TAURI_SIGNING_PRIVATE_KEY }}
          TAURI_SIGNING_PRIVATE_KEY_PASSWORD: ${{ secrets.TAURI_SIGNING_PRIVATE_KEY_PASSWORD }}
        with:
          projectPath: .
          tauriScript: pnpm --dir ui tauri
          args: --target universal-apple-darwin --config src-tauri/tauri.bundle.conf.json --config src-tauri/tauri.updater.conf.json
          tagName: ${{ github.ref_name }}
          releaseName: Asterism ${{ github.ref_name }}
          releaseDraft: true
          includeUpdaterJson: true
```

- `includeUpdaterJson: true` で `latest.json` も作って置く。`releaseDraft: true` なので、中身を確かめてから GitHub の画面で公開する（公開するまでアプリは見つけない）
- 推測: action の入力の名前（`tauriScript`・`includeUpdaterJson` など）は action の版で変わることがあるので、使う版の README で確かめる
