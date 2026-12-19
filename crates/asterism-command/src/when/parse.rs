use super::ast::{CompareOp, Expr, Literal};

/// 構文の誤り。`at` は式の先頭からの文字数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    pub at: usize,
    pub message: String,
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} 文字目: {}", self.at + 1, self.message)
    }
}

/// `when` 式を読む。優先順位は弱い順に `||` → `&&` → `!` → 比較（`a == b` などは 1 つの項）。
pub fn parse(src: &str) -> Result<Expr, ParseError> {
    let mut p = Parser { s: src.chars().collect(), i: 0 };
    let e = p.or()?;
    p.ws();
    if p.i < p.s.len() {
        return Err(p.err("式の終わりに余分な文字があります"));
    }
    Ok(e)
}

struct Parser {
    s: Vec<char>,
    i: usize,
}

impl Parser {
    fn err(&self, m: &str) -> ParseError {
        ParseError { at: self.i, message: m.into() }
    }

    fn ws(&mut self) {
        while self.s.get(self.i).is_some_and(|c| c.is_whitespace()) {
            self.i += 1;
        }
    }

    fn eat(&mut self, tok: &str) -> bool {
        self.ws();
        let t: Vec<char> = tok.chars().collect();
        if self.s[self.i..].starts_with(&t) {
            self.i += t.len();
            true
        } else {
            false
        }
    }

    /// 次が単語 `word` なら読む（`in` が `inDebugMode` の頭に一致しないように）。
    fn eat_word(&mut self, word: &str) -> bool {
        self.ws();
        let save = self.i;
        if self.eat(word) && !self.s.get(self.i).is_some_and(|c| is_key_char(*c)) {
            return true;
        }
        self.i = save;
        false
    }

    fn or(&mut self) -> Result<Expr, ParseError> {
        let mut e = self.and()?;
        while self.eat("||") {
            e = Expr::Or(Box::new(e), Box::new(self.and()?));
        }
        Ok(e)
    }

    fn and(&mut self) -> Result<Expr, ParseError> {
        let mut e = self.unary()?;
        while self.eat("&&") {
            e = Expr::And(Box::new(e), Box::new(self.unary()?));
        }
        Ok(e)
    }

    fn unary(&mut self) -> Result<Expr, ParseError> {
        self.ws();
        // `!=` は比較なので、`!` の直後が `=` でないときだけ否定
        if self.s.get(self.i) == Some(&'!') && self.s.get(self.i + 1) != Some(&'=') {
            self.i += 1;
            return Ok(Expr::Not(Box::new(self.unary()?)));
        }
        self.primary()
    }

    fn primary(&mut self) -> Result<Expr, ParseError> {
        if self.eat("(") {
            let e = self.or()?;
            if !self.eat(")") {
                return Err(self.err("`)` がありません"));
            }
            return Ok(e);
        }
        let key = self.key()?;
        match key.as_str() {
            "true" => return Ok(Expr::True),
            "false" => return Ok(Expr::False),
            _ => {}
        }
        self.ws();
        for (tok, op) in [
            ("===", CompareOp::Eq),
            ("!==", CompareOp::Ne),
            ("==", CompareOp::Eq),
            ("!=", CompareOp::Ne),
            (">=", CompareOp::Ge),
            ("<=", CompareOp::Le),
            (">", CompareOp::Gt),
            ("<", CompareOp::Lt),
        ] {
            if self.eat(tok) {
                return Ok(Expr::Compare { key, op, value: self.value()? });
            }
        }
        if self.eat("=~") {
            let (pattern, flags) = self.regex()?;
            return Ok(Expr::Matches { key, pattern, flags });
        }
        if self.eat_word("not") {
            if !self.eat_word("in") {
                return Err(self.err("`not` の後には `in` が必要です"));
            }
            return Ok(Expr::In { key, container: self.key()?, negated: true });
        }
        if self.eat_word("in") {
            return Ok(Expr::In { key, container: self.key()?, negated: false });
        }
        Ok(Expr::Key(key))
    }

    fn key(&mut self) -> Result<String, ParseError> {
        self.ws();
        let start = self.i;
        while self.s.get(self.i).is_some_and(|c| is_key_char(*c)) {
            self.i += 1;
        }
        if self.i == start {
            return Err(self.err("文脈のキーがありません"));
        }
        Ok(self.s[start..self.i].iter().collect())
    }

    /// 右辺の値。`'...'` は中身をそのまま、引用符のないものは空白・`)`・`&&`・`||` の手前まで。
    fn value(&mut self) -> Result<Literal, ParseError> {
        self.ws();
        if self.s.get(self.i) == Some(&'\'') {
            self.i += 1;
            let start = self.i;
            while self.s.get(self.i).is_some_and(|c| *c != '\'') {
                self.i += 1;
            }
            if self.i >= self.s.len() {
                return Err(self.err("`'` が閉じていません"));
            }
            let v: String = self.s[start..self.i].iter().collect();
            self.i += 1;
            return Ok(Literal::Str(v));
        }
        let start = self.i;
        while let Some(c) = self.s.get(self.i) {
            let rest: String = self.s[self.i..].iter().take(2).collect();
            if c.is_whitespace() || *c == ')' || rest == "&&" || rest == "||" {
                break;
            }
            self.i += 1;
        }
        if self.i == start {
            return Err(self.err("比較の右辺に値がありません"));
        }
        let v: String = self.s[start..self.i].iter().collect();
        Ok(match v.as_str() {
            "true" => Literal::Bool(true),
            "false" => Literal::Bool(false),
            _ => Literal::Str(v),
        })
    }

    /// `/pattern/flags`。パターンの中の `\/` は `/` のまま正規表現に渡す。
    fn regex(&mut self) -> Result<(String, String), ParseError> {
        self.ws();
        if self.s.get(self.i) != Some(&'/') {
            return Err(self.err("`=~` の右辺は /正規表現/ の形で指定してください"));
        }
        self.i += 1;
        let mut pattern = String::new();
        loop {
            match self.s.get(self.i) {
                None => return Err(self.err("正規表現の `/` が閉じていません")),
                Some('\\') if self.s.get(self.i + 1).is_some() => {
                    pattern.push('\\');
                    pattern.push(self.s[self.i + 1]);
                    self.i += 2;
                }
                Some('/') => {
                    self.i += 1;
                    break;
                }
                Some(c) => {
                    pattern.push(*c);
                    self.i += 1;
                }
            }
        }
        let start = self.i;
        while self.s.get(self.i).is_some_and(|c| c.is_ascii_alphabetic()) {
            self.i += 1;
        }
        let flags: String = self.s[start..self.i].iter().collect();
        if let Some(bad) = flags.chars().find(|c| !"imsugy".contains(*c)) {
            return Err(self.err(&format!("正規表現のフラグ `{bad}` は使用できません（使えるのは i・m・s・u）")));
        }
        // 同じフラグを 2 回書いたものは断る（TypeScript の RegExp と同じ）
        if let Some((_, dup)) = flags.char_indices().find(|&(i, c)| flags[..i].contains(c)) {
            return Err(self.err(&format!("正規表現のフラグ `{dup}` が重複しています")));
        }
        Ok((pattern, flags))
    }
}

fn is_key_char(c: char) -> bool {
    c.is_alphanumeric() || matches!(c, '_' | '.' | '-' | ':' | '$')
}
