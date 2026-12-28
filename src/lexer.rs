#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
	Var,
	If,
	Then,
	ElseIf,
	Else,
	End,
	True,
	Func,
	Return,
	False,
	Info,
	Warn,
	Error,
	Ident(String),
	NumberInt(i64),
	NumberFloat(f64),
	Str(String),
	Eq,
	Neq,
	Concat,
	Dot,
	Plus,
	Minus,
	Star,
	Slash,
	Assign,
	Colon,
	Semi,
	Comma,
	LParen,
	RParen,
	LBracket,
	RBracket,
	While,
    Do,
    For,
    Loop,
    Until,
	And,
    Or,
    Not,
	Lt,
	Gt,
	Lte,
	Gte,
	Eof,
}

#[derive(Debug, Clone)]
pub struct Token {
	pub kind: TokenKind,
	pub lexeme: String,
	pub line: usize,
}

pub fn tokenize(source: &str) -> Result<Vec<Token>, String> {
	let chars: Vec<char> = source.chars().collect();
	let n = chars.len();
	let mut i = 0;
	let mut line = 1;
	let mut tokens = Vec::new();

	while i < n {
		let ch = chars[i];

		if ch == '[' && i + 1 < n && chars[i + 1] == '[' {
			let start_line = line;
			i += 2; // tiêu thụ '[['
			let mut buf = String::new();
			let mut closed = false;

			while i < n {
				if chars[i] == ']' && i + 1 < n && chars[i + 1] == ']' {
					i += 2; // tiêu thụ ']]'
					closed = true;
					break;
				}
				if chars[i] == '\n' {
					line += 1;
				}
				buf.push(chars[i]);
				i += 1;
			}

			if !closed {
				return Err(format!("[ERROR|{}]: Unterminated multi-line string '[['", start_line));
			}

			let lex = format!("[[{}]]", buf);
			tokens.push(Token {
				kind: TokenKind::Str(buf),
				lexeme: lex,
				line: start_line,
			});
			continue;
		}

		//end line
		if ch == '\n' {
			line += 1;
			i += 1;
			continue;
		}
		if ch == ' ' || ch == '\t' || ch == '\r' {
			i += 1;
			continue;
		}

		// comment
		if ch == '-' && i + 1 < n && chars[i + 1] == '-' {
			while i < n && chars[i] != '\n' {
				i += 1;
			}
			continue;
		}

		//math
		if i + 1 < n {
			let two: String = [chars[i], chars[i + 1]].iter().collect();
			let kind_opt = match two.as_str() {
				"<=" => Some(TokenKind::Lte),
				">=" => Some(TokenKind::Gte),
				"==" => Some(TokenKind::Eq),
				"!=" => Some(TokenKind::Neq),
				".." => Some(TokenKind::Concat),
				_ => None,
			};
			if let Some(kind) = kind_opt {
				tokens.push(Token {
					kind,
					lexeme: two,
					line,
				});
				i += 2;
				continue;
			}
		}

		//Strings '' and ""
		if ch == '\'' || ch == '"' {
			let quote = ch;
			i += 1;
			let start_line = line;
			let mut buf = String::new();
			while i < n && chars[i] != quote {
				if chars[i] == '\n' {
					line += 1;
				}
				buf.push(chars[i]);
				i += 1;
			}
			if i >= n {
				return Err(format!("[ERROR|{}]: Missing Close string", start_line));
			}
			i += 1;
			let lex = format!("{}{}{}", quote, buf, quote);
			tokens.push(Token {
				kind: TokenKind::Str(buf),
				lexeme: lex,
				line: start_line,
			});
			continue;
		}

		if ch == '=' {
			tokens.push(Token {
				kind: TokenKind::Assign,
				lexeme: "=".to_string(),
				line,
			});
			i += 1;
			continue;
		}

		if ch.is_ascii_digit() {
			let start = i;
			let mut has_dot = false;
			while i < n {
				if chars[i].is_ascii_digit() {
					i += 1;
				} else if chars[i] == '.' && !has_dot && (i + 1 >= n || chars[i + 1] != '.') {
					// Chỉ coi là dấu thập phân nếu có chữ số ngay sau nó
					if i + 1 < n && chars[i + 1].is_ascii_digit() {
						has_dot = true;
						i += 1;
					} else {
						break;
					}
				} else {
					break;
				}
			}
			let raw: String = chars[start..i].iter().collect();
			if has_dot {
				let val: f64 = raw
					.parse()
					.map_err(|_| format!("[ERROR|{}]: Float invalid '{}'", line, raw))?;
				tokens.push(Token {
					kind: TokenKind::NumberFloat(val),
					lexeme: raw,
					line,
				});
			} else {
				let val: i64 = raw
					.parse()
					.map_err(|_| format!("[ERROR|{}]: Number invalid '{}'", line, raw))?;
				tokens.push(Token {
					kind: TokenKind::NumberInt(val),
					lexeme: raw,
					line,
				});
			}
			continue;
		}

		if ch.is_ascii_alphabetic() || ch == '_' {
			let start = i;
			while i < n && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
				i += 1;
			}
			let word: String = chars[start..i].iter().collect();
			let kind = match word.as_str() {
				"var" => TokenKind::Var,
				"if" => TokenKind::If,
				"then" => TokenKind::Then,
				"elseif" => TokenKind::ElseIf,
				"else" => TokenKind::Else,
				"end" => TokenKind::End,
				"true" => TokenKind::True,
				"false" => TokenKind::False,
				"func" => TokenKind::Func,
				"return" => TokenKind::Return,
				"while" => TokenKind::While,
                "do" => TokenKind::Do,
                "for" => TokenKind::For,
                "loop" => TokenKind::Loop,
                "until" | "untill" => TokenKind::Until,
				"INFO" => TokenKind::Info,
				"WARN" => TokenKind::Warn,
				"ERROR" => TokenKind::Error,
				"and" => TokenKind::And,
                "or" => TokenKind::Or,
                "not" => TokenKind::Not,
				_ => TokenKind::Ident(word.clone()),
			};
			tokens.push(Token {
				kind,
				lexeme: word,
				line,
			});
			continue;
		}

		let single_opt = match ch {
			'<' => Some(TokenKind::Lt),
			'>' => Some(TokenKind::Gt),
			'.' => Some(TokenKind::Dot),
			'+' => Some(TokenKind::Plus),
			'-' => Some(TokenKind::Minus),
			'*' => Some(TokenKind::Star),
			'/' => Some(TokenKind::Slash),
			'=' => Some(TokenKind::Assign),
			':' => Some(TokenKind::Colon),
			';' => Some(TokenKind::Semi),
			',' => Some(TokenKind::Comma),
			'(' => Some(TokenKind::LParen),
			')' => Some(TokenKind::RParen),
			'[' => Some(TokenKind::LBracket),
			']' => Some(TokenKind::RBracket),
			_ => None,
		};
		if let Some(kind) = single_opt {
			tokens.push(Token {
				kind,
				lexeme: ch.to_string(),
				line,
			});
			i += 1;
			continue;
		};
		return Err(format!("[ERROR|{}]: Contain unsuport character '{}'", line, ch));
	}
	tokens.push(Token {
		kind: TokenKind::Eof,
		lexeme: String::new(),
		line,
	});
	Ok(tokens)
}