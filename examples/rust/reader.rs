//! Read one data form, never evaluate it. ASCII tokens, lists, comments.
#[derive(Debug, PartialEq, Eq)]
enum Form {
    Integer(i64),
    Symbol(String),
    List(Vec<Form>),
}

fn read(text: &str) -> Result<Form, &'static str> {
    if !text.is_ascii() || text.len() > 4096 {
        return Err("input limit");
    }
    let mut tokens = Vec::new();
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b' ' | b'\t' | b'\r' | b'\n' => i += 1,
            b';' => {
                while i < bytes.len() && bytes[i] != b'\n' {
                    i += 1;
                }
            }
            b'(' | b')' => {
                tokens.push(&text[i..i + 1]);
                i += 1;
            }
            _ => {
                let start = i;
                while i < bytes.len() && !b"(); \t\r\n".contains(&bytes[i]) {
                    i += 1;
                }
                tokens.push(&text[start..i]);
            }
        }
    }

    fn form(t: &str, ts: &mut std::slice::Iter<'_, &str>, depth: usize)
        -> Result<Form, &'static str>
    {
        if depth > 32 {
            return Err("nesting limit");
        }
        if t == "(" {
            let mut children = Vec::new();
            loop {
                match ts.next() {
                    Some(&")") => return Ok(Form::List(children)),
                    Some(child) => children.push(form(child, ts, depth + 1)?),
                    None => return Err("unclosed list"),
                }
            }
        }
        let digits = t.strip_prefix(['+', '-']).unwrap_or(t);
        if !digits.is_empty() && digits.bytes().all(|c| c.is_ascii_digit()) {
            return t.parse().map(Form::Integer).map_err(|_| "integer range");
        }
        let mut chars = t.bytes();
        if chars.next().is_some_and(|c| c.is_ascii_alphabetic())
            && chars.all(|c| c.is_ascii_alphanumeric() || c == b'-')
        {
            return Ok(Form::Symbol(t.to_ascii_uppercase()));
        }
        Err("unsupported token")
    }

    let mut ts = tokens.iter();
    let result = form(ts.next().copied().unwrap_or(""), &mut ts, 0)?;
    if ts.next().is_some() {
        return Err("multiple forms");
    }
    Ok(result)
}

fn render(x: &Form) -> String {
    match x {
        Form::Integer(n) => n.to_string(),
        Form::Symbol(s) => s.clone(),
        Form::List(xs) => format!("({})", xs.iter().map(render).collect::<Vec<_>>().join(" ")),
    }
}

fn checks() {
    for n in -128..128 {
        let value = read(&format!("(a {n} (b))")).unwrap();
        assert_eq!(value, Form::List(vec![
            Form::Symbol("A".into()), Form::Integer(n),
            Form::List(vec![Form::Symbol("B".into())]),
        ]));
        assert_eq!(read(&render(&value)).unwrap(), value);
    }
    assert_eq!(render(&read("(a; comment )\n ())").unwrap()), "(A ())");
    assert_eq!(read("-9223372036854775808"), Ok(Form::Integer(i64::MIN)));
    for x in ["", "(", ")", "a b", "#.(run)", "(a . b)", "'a",
              "\"s\"", "é", "9223372036854775808",
              &format!("{}a{}", "(".repeat(34), ")".repeat(34)),
              &"a".repeat(4097)] {
        assert!(read(x).is_err(), "{x}");
    }
}

#[test]
fn reader_checks() { checks(); }

fn main() {
    if std::env::args().nth(1).as_deref() == Some("--test") {
        checks();
        println!("256 reader round trips and edge cases passed.");
    } else {
        println!("{}", render(&read("(item -12 (red blue) ; optional label\n ())").unwrap()));
    }
}
