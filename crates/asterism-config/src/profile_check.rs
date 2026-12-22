//! 既定のプロファイル（`terminal.default_profile`）が、合成した `terminal.profiles` にあるか。
//! 無い名前は捨てて下の階層の値に戻す（そのままだと、その名前のタブが既定のシェルで開く）。

use crate::{resolve::Resolved, warning::ConfigWarning};

const PATH: &str = "terminal.default_profile";

/// 無ければ、捨てる値（`rejected`）と警告に足す。プロファイルは下の階層にあってもよいので、合成した後の値で見る
pub(crate) fn reject_missing_default_profile(r: &mut Resolved) {
    let t = &r.config.terminal;
    if t.profiles.contains_key(&t.default_profile) {
        return;
    }
    let layer = r.provenance.get(PATH).copied();
    let message = format!("この値は無視しました: プロファイル「{}」はありません", t.default_profile);
    r.warnings.push(ConfigWarning { layer, path: PATH.into(), message });
    r.rejected.push((PATH.split('.').map(String::from).collect(), layer));
}
