//! 链式命令拆分（Python `_split_chain` / `_match_chain_op`）与 bash -c 脚本拆分。

use once_cell::sync::Lazy;
use regex::Regex;

/// 顶层链式分隔符。`>&` / `&>` 是重定向，不当作后台 `&`。
fn match_chain_op(chars: &[char], index: usize) -> Option<String> {
    // starts_with(("&&", "||", "|&"), index)
    if index + 1 < chars.len() {
        let two: String = chars[index..index + 2].iter().collect();
        if two == "&&" || two == "||" || two == "|&" {
            return Some(two);
        }
    }
    let char = chars[index];
    if char == ';' || char == '|' || char == '\n' {
        return Some(char.to_string());
    }
    if char != '&' {
        return None;
    }
    let prev = if index > 0 { chars[index - 1] } else { '\0' };
    let next = if index + 1 < chars.len() {
        chars[index + 1]
    } else {
        '\0'
    };
    if prev == '>' || next == '>' {
        return None;
    }
    Some(char.to_string())
}

/// 拆开顶层 `&&` / `||` / `;` / `|` / `&` / 换行。
///
/// 单引号内全部字面量。双引号内仍识别 `$(...)` 和反引号。括号帧
/// 记录被命令替换打断的双引号，闭合后恢复。不配对时返回 None。
pub fn split_chain(command: &str) -> Option<Vec<String>> {
    let chars: Vec<char> = command.chars().collect();
    let n = chars.len();

    let mut segments: Vec<String> = Vec::new();
    let mut nested: Vec<String> = Vec::new();
    let mut buf = String::new();
    let mut quote: Option<char> = None;
    let mut backtick = false;
    // 每层括号要恢复的引号；None 表示进入时不在双引号里。
    let mut frames: Vec<Option<char>> = Vec::new();
    let mut inner_start: Option<usize> = None;
    let mut backtick_resume: Option<char> = None;
    let mut found_op = false;
    let mut i = 0;

    // flush(): 段落收尾。
    macro_rules! flush {
        () => {{
            segments.push(buf.trim().to_string());
            buf.clear();
        }};
    }
    // top(): 是否处于顶层（无括号帧、无反引号）。
    macro_rules! top {
        () => {
            frames.is_empty() && !backtick
        };
    }
    // begin_group(start, suspend_quote): 进入一层括号帧。
    macro_rules! begin_group {
        ($start:expr, $suspend_quote:expr) => {{
            if $suspend_quote && quote == Some('"') {
                frames.push(Some('"'));
                quote = None;
            } else {
                frames.push(None);
            }
            if frames.len() == 1 {
                inner_start = Some($start);
            }
        }};
    }

    while i < n {
        let char = chars[i];

        if quote == Some('\'') {
            if top!() {
                buf.push(char);
            }
            if char == '\'' {
                quote = None;
            }
            i += 1;
            continue;
        }

        if quote == Some('"') {
            if char == '\\' && i + 1 < n {
                if top!() {
                    buf.push(char);
                    buf.push(chars[i + 1]);
                }
                i += 2;
                continue;
            }
            if char == '`' {
                if frames.is_empty() {
                    inner_start = Some(i + 1);
                }
                backtick = true;
                backtick_resume = Some('"');
                quote = None;
                i += 1;
                continue;
            }
            if char == '$' && i + 1 < n && chars[i + 1] == '(' {
                let start = i + 2;
                begin_group!(start, true);
                i += 2;
                continue;
            }
            if top!() {
                buf.push(char);
            }
            if char == '"' {
                quote = None;
            }
            i += 1;
            continue;
        }

        if backtick {
            if char == '`' {
                backtick = false;
                if frames.is_empty() && inner_start.is_some() {
                    let start = inner_start.unwrap();
                    let piece: String = chars[start..i].iter().collect();
                    nested.push(piece.trim().to_string());
                    inner_start = None;
                }
                if let Some(resume) = backtick_resume.take() {
                    quote = Some(resume);
                }
            }
            i += 1;
            continue;
        }

        if char == '\\' && i + 1 < n {
            if top!() {
                buf.push('\\');
                buf.push(chars[i + 1]);
            }
            i += 2;
            continue;
        }

        if char == '\'' || char == '"' {
            quote = Some(char);
            if top!() {
                buf.push(char);
            }
            i += 1;
            continue;
        }

        if char == '`' {
            if frames.is_empty() {
                inner_start = Some(i + 1);
            }
            backtick = true;
            i += 1;
            continue;
        }

        if char == '$' && i + 1 < n && chars[i + 1] == '(' {
            let start = i + 2;
            begin_group!(start, false);
            i += 2;
            continue;
        }

        if char == '(' {
            let start = i + 1;
            begin_group!(start, false);
            i += 1;
            continue;
        }

        if char == ')' {
            if frames.is_empty() {
                return None;
            }
            let resume = frames.pop().unwrap();
            let end = i;
            i += 1;
            if resume == Some('"') {
                quote = Some('"');
            }
            if frames.is_empty() && inner_start.is_some() {
                let start = inner_start.unwrap();
                let piece: String = chars[start..end].iter().collect();
                nested.push(piece.trim().to_string());
                inner_start = None;
            }
            continue;
        }

        if top!() {
            if let Some(op) = match_chain_op(&chars, i) {
                found_op = true;
                flush!();
                i += op.chars().count();
                continue;
            }
            buf.push(char);
        }
        i += 1;
    }

    if quote.is_some() || backtick || !frames.is_empty() {
        return None;
    }

    flush!();

    let nested_parts: Vec<String> = nested.into_iter().filter(|seg| !seg.is_empty()).collect();
    let mut pieces: Vec<String> = if found_op {
        segments.clone()
    } else {
        segments.into_iter().filter(|seg| !seg.is_empty()).collect()
    };
    pieces.extend(nested_parts.clone());
    if !found_op && nested_parts.is_empty() {
        return None;
    }
    if !pieces.iter().any(|piece| !piece.is_empty()) {
        return None;
    }
    if pieces.len() == 1 && pieces[0] == command.trim() {
        return None;
    }
    Some(pieces)
}

/// `re.split(r"\s*(?:&&|\|\||;|\|)\s*", script)` 的等价实现。
static SCRIPT_SPLIT: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"\s*(?:&&|\|\||;|\|)\s*").expect("valid split regex"));

/// 把 bash -c 脚本按安全分隔符拆开。
pub fn split_shell_script(script: &str) -> Vec<String> {
    SCRIPT_SPLIT.split(script).map(str::to_string).collect()
}
