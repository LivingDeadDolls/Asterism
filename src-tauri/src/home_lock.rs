//! 同じホーム（ASTERISM_HOME、無ければ ~/.asterism）で動くアプリを 1 つにする。
//! 2 つが同じ DB を持つと、それぞれが持つタスクの一覧を保存し合い、後に保存した側が先の変更を消すため。

use std::{
    fs::{File, OpenOptions},
    path::Path,
};

/// ホームのロックを取る。ほかのアプリが持っていたら、理由を返す。返したファイルを閉じるまで（アプリが終わるまで）持つ
pub fn acquire(home: &Path) -> Result<File, String> {
    std::fs::create_dir_all(home).map_err(|e| e.to_string())?;
    let file = OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(home.join("asterism.lock"))
        .map_err(|e| e.to_string())?;
    match file.try_lock() {
        Ok(()) => Ok(file),
        Err(std::fs::TryLockError::WouldBlock) => {
            Err(format!("ほかの Asterism が同じホーム（{}）で動いています", home.display()))
        }
        Err(std::fs::TryLockError::Error(e)) => Err(e.to_string()),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_second_holder_of_the_same_home_is_refused() {
        let home = tempfile::tempdir().unwrap();
        let first = super::acquire(home.path()).unwrap();
        assert!(super::acquire(home.path()).unwrap_err().contains("動いています"));
        drop(first);
        assert!(super::acquire(home.path()).is_ok(), "先のアプリが終われば取れる");
    }
}
