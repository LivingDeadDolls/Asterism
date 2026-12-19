/// `when` 式の構文木。
#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    True,
    False,
    /// 文脈のキーそのもの（値が真か）
    Key(String),
    Not(Box<Expr>),
    And(Box<Expr>, Box<Expr>),
    Or(Box<Expr>, Box<Expr>),
    /// `key == value` など。右辺は値で、文脈から引かない
    Compare {
        key: String,
        op: CompareOp,
        value: Literal,
    },
    /// `key =~ /pattern/flags`
    Matches {
        key: String,
        pattern: String,
        flags: String,
    },
    /// `key in other` / `key not in other`（other は文脈のキー）
    In {
        key: String,
        container: String,
        negated: bool,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompareOp {
    Eq,
    Ne,
    Gt,
    Ge,
    Lt,
    Le,
}

/// 右辺の値。引用符のないものは文字列（`true` / `false` だけは真偽値）。
#[derive(Debug, Clone, PartialEq)]
pub enum Literal {
    Bool(bool),
    Str(String),
}
