//! macOS の機能を呼ぶ adapter（URL を既定のブラウザで開く、ファイルを既定のアプリで開く・Finder で出す、貼り付けた画像を保存する、クラッシュを手元に書く、キーチェーンを読み書きする）。

pub mod crash;
pub mod keychain;
pub mod open_path;
pub mod open_url;
pub mod paste_image;
