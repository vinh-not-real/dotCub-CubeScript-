use crate::ast::{Expr, Stmt};
use crate::lexer::{Token, TokenKind};

pub struct Parser {
	tokens: Vec<Token>,
	pos: usize,
}

impl Parser {
	pub fn new(tokens: Vec<Token>) -> Self {
		Self { tokens, pos: 0 }
	}

	fn cur(&self) -> &Token {
		&self.tokens[self.pos]
	}

	fn peek(&self, offset: usize) -> &Token {
		let idx = (self.pos + offset).min(self.tokens.len() - 1);
		&self.tokens[idx]
	}

	fn advance(&mut self) -> Token {
		let tok = self.cur().clone();
		if !matches!(tok.kind, TokenKind::Eof) {
			self.pos += 1;
		}
		tok
	}

	fn match_kind(&mut self, expected: &TokenKind) -> bool {
		if std::mem::discriminant(&self.cur().kind) == std::mem::discriminant(expected) {
			self.advance();
			true
		} else {
			false
		}
	}

	fn expect_kind(&mut self, expected: &TokenKind, msg: &str) -> Result<Token, String> {
		if std::mem::discriminant(&self.cur().kind) == std::mem::discriminant(expected) {
			Ok(self.advance())
		} else {
			let tok = self.cur();
			Err(format!("{}: {} (met '{}').", tok.line, msg, tok.lexeme))
		}
	}

	fn skip_semis(&mut self) {
		while self.match_kind(&TokenKind::Semi) {}
	}

	pub fn parse_program(&mut self) -> Result<Vec<Stmt>, String> {
		let mut stmts = Vec::new();
		self.skip_semis();
		while !matches!(self.cur().kind, TokenKind::Eof) {
			stmts.push(self.parse_stmt()?);
			self.skip_semis();
		}
		Ok(stmts)
	}

	fn parse_block(&mut self, stop: &[TokenKind]) -> Result<Vec<Stmt>, String> {
		let mut stmts = Vec::new();
		self.skip_semis();
		while !matches!(self.cur().kind, TokenKind::Eof) {
			if stop
				.iter()
				.any(|k| std::mem::discriminant(&self.cur().kind) == std::mem::discriminant(k))
			{
				break;
			}
			stmts.push(self.parse_stmt()?);
			self.skip_semis();
		}
		Ok(stmts)
	}

	fn parse_stmt(&mut self) -> Result<Stmt, String> {
		let line = self.cur().line;
		match &self.cur().kind {
			TokenKind::Var => {
				self.advance(); // 'var'
				let name = match self.advance().kind {
					TokenKind::Ident(n) => n,
					_ => return Err(format!("{}: Awaited variable name for 'var'.", line)),
				};

				let type_name = if self.match_kind(&TokenKind::Colon) {
					match self.advance().kind {
						TokenKind::Ident(t) => Some(t),
						_ => return Err(format!("{}: Awaited varType ':'.", line)),
					}
				} else {
					None
				};

				let expr = if self.match_kind(&TokenKind::Assign) {
					Some(self.parse_expr()?)
				} else {
					None
				};

				Ok(Stmt::VarDecl {
					name,
					type_name,
					expr,
					line,
				})
			}
			TokenKind::If => self.parse_if(),
			TokenKind::Func => self.parse_func(),
			TokenKind::Return => {
			    self.advance(); // 'return'
			    let expr = if matches!(
			        self.cur().kind,
			        TokenKind::End | TokenKind::Else | TokenKind::ElseIf | TokenKind::Semi | TokenKind::Eof
			    ) {
			        None
			    } else {
			        Some(self.parse_expr()?)
			    };
			    Ok(Stmt::Return(expr))
			}
			TokenKind::While => self.parse_while(),
            TokenKind::For => self.parse_for(),
            TokenKind::Loop => self.parse_loop_until(),
			TokenKind::Ident(name) => {
				if matches!(self.peek(1).kind, TokenKind::Assign) {
					let var_name = name.clone();
					self.advance(); // Ident
					self.advance(); // '='
					let expr = self.parse_expr()?;
					Ok(Stmt::Assign {
						name: var_name,
						expr,
						line,
					})
				} else {
					Ok(Stmt::ExprStmt(self.parse_expr()?))
				}
			}
			_ => Ok(Stmt::ExprStmt(self.parse_expr()?)),
		}
	}

	fn parse_if(&mut self) -> Result<Stmt, String> {
		self.advance(); // 'if'
		let cond = self.parse_expr()?;
		self.expect_kind(&TokenKind::Then, "Awaited 'then' for 'if'")?;
		let body = self.parse_block(&[TokenKind::ElseIf, TokenKind::Else, TokenKind::End])?;
		let mut branches = vec![(cond, body)];

		while self.match_kind(&TokenKind::ElseIf) {
			let e_cond = self.parse_expr()?;
			self.expect_kind(&TokenKind::Then, "Awaited 'then' after 'elseif'")?;
			let e_body = self.parse_block(&[TokenKind::ElseIf, TokenKind::Else, TokenKind::End])?;
			branches.push((e_cond, e_body));
		}

		let else_stmts = if self.match_kind(&TokenKind::Else) {
			self.parse_block(&[TokenKind::End])?
		} else {
			Vec::new()
		};

		self.expect_kind(&TokenKind::End, "Awaited 'end' to close 'if'")?;
		Ok(Stmt::If {
			branches,
			else_stmts,
		})
	}

	fn parse_expr(&mut self) -> Result<Expr, String> {
		self.parse_or()
	}

	fn parse_or(&mut self) -> Result<Expr, String> {
        let mut node = self.parse_and()?;
        while matches!(self.cur().kind, TokenKind::Or) {
            let line = self.cur().line;
            self.advance();
            let right = self.parse_and()?;
            node = Expr::Binary {
                left: Box::new(node),
                op: "or".to_string(),
                right: Box::new(right),
                line,
            };
        }
        Ok(node)
    }

    fn parse_and(&mut self) -> Result<Expr, String> {
        let mut node = self.parse_not()?;
        while matches!(self.cur().kind, TokenKind::And) {
            let line = self.cur().line;
            self.advance();
            let right = self.parse_not()?;
            node = Expr::Binary {
                left: Box::new(node),
                op: "and".to_string(),
                right: Box::new(right),
                line,
            };
        }
        Ok(node)
    }

    fn parse_not(&mut self) -> Result<Expr, String> {
        if matches!(self.cur().kind, TokenKind::Not) {
            let line = self.cur().line;
            self.advance();
            let expr = self.parse_not()?;
            return Ok(Expr::Unary {
                op: "not".to_string(),
                expr: Box::new(expr),
                line,
            });
        }
        self.parse_comparison()
    }

	fn parse_comparison(&mut self) -> Result<Expr, String> {
		let mut node = self.parse_concat()?;
		loop {
			let op = match self.cur().kind {
				TokenKind::Eq => "==",
				TokenKind::Neq => "!=",
				TokenKind::Lt => "<",
				TokenKind::Gt => ">",
				TokenKind::Lte => "<=",
				TokenKind::Gte => ">=",
				_ => break,
			};
			let line = self.cur().line;
			self.advance();
			let right = self.parse_concat()?;
			node = Expr::Binary {
				left: Box::new(node),
				op: op.to_string(),
				right: Box::new(right),
				line,
			};
		}
		Ok(node)
	}

	fn parse_concat(&mut self) -> Result<Expr, String> {
		let mut node = self.parse_add()?;
		while matches!(self.cur().kind, TokenKind::Concat) {
			let line = self.cur().line;
			self.advance();
			let right = self.parse_add()?;
			node = Expr::Binary {
				left: Box::new(node),
				op: "..".to_string(),
				right: Box::new(right),
				line,
			};
		}
		Ok(node)
	}

	fn parse_add(&mut self) -> Result<Expr, String> {
		let mut node = self.parse_mul()?;
		loop {
			let op = match self.cur().kind {
				TokenKind::Plus => "+",
				TokenKind::Minus => "-",
				_ => break,
			};
			let line = self.cur().line;
			self.advance();
			let right = self.parse_mul()?;
			node = Expr::Binary {
				left: Box::new(node),
				op: op.to_string(),
				right: Box::new(right),
				line,
			};
		}
		Ok(node)
	}

	fn parse_mul(&mut self) -> Result<Expr, String> {
		let mut node = self.parse_primary()?;
		loop {
			let op = match self.cur().kind {
				TokenKind::Star => "*",
				TokenKind::Slash => "/",
				_ => break,
			};
			let line = self.cur().line;
			self.advance();
			let right = self.parse_primary()?;
			node = Expr::Binary {
				left: Box::new(node),
				op: op.to_string(),
				right: Box::new(right),
				line,
			};
		}
		Ok(node)
	}

	fn parse_primary(&mut self) -> Result<Expr, String> {
		let line = self.cur().line;
		let tok = self.advance();
		match tok.kind {
			TokenKind::NumberInt(v) => self.parse_postfix(Expr::Int(v)),
			TokenKind::NumberFloat(v) => self.parse_postfix(Expr::Float(v)),
			TokenKind::Str(s) => self.parse_postfix(Expr::Str(s)),
			TokenKind::True => self.parse_postfix(Expr::Bool(true)),
			TokenKind::False => self.parse_postfix(Expr::Bool(false)),
			TokenKind::Ident(name) => {
				if self.match_kind(&TokenKind::LParen) {
					let mut args = Vec::new();
					if !matches!(self.cur().kind, TokenKind::RParen) {
						args.push(self.parse_expr()?);
						while self.match_kind(&TokenKind::Comma) {
							args.push(self.parse_expr()?);
						}
					}
					self.expect_kind(&TokenKind::RParen, "Awaited')' function close")?;
					self.parse_postfix(Expr::Call {
						callee: name,
						args,
						line,
					})
				} else {
					self.parse_postfix(Expr::Ident { name, line })
				}
			}
			TokenKind::LParen => {
				let expr = self.parse_expr()?;
				self.expect_kind(&TokenKind::RParen, "Awaited ')' close paren")?;
				self.parse_postfix(expr)
			}
			TokenKind::LBracket => {
				let mut items = Vec::new();
				if !matches!(self.cur().kind, TokenKind::RBracket) {
					items.push(self.parse_expr()?);
					while self.match_kind(&TokenKind::Comma) {
						items.push(self.parse_expr()?);
					}
				}
				self.expect_kind(&TokenKind::RBracket, "Mong đợi ']' kết thúc danh sách")?;
				self.parse_postfix(Expr::Array(items))
			}

			_ => Err(format!("{}: Not await '{}'.", tok.line, tok.lexeme)),
		}
	}
	fn parse_func(&mut self) -> Result<Stmt, String> {
	    let line = self.cur().line;
	    self.advance(); // 'func'
	
	    let first_name = match self.advance().kind {
	        TokenKind::Ident(n) => n,
	        _ => return Err(format!("{}: Awaited func name 'func'", line)),
	    };
	
	    let (target, name) = if self.match_kind(&TokenKind::Colon) {
	        let method_name = match self.advance().kind {
	            TokenKind::Ident(n) => n,
	            _ => {
	                return Err(format!(
	                    "{}: Awaited function name: '{}:'.",
	                    line, first_name
	                ))
	            }
	        };
	        (Some(first_name), method_name)
	    } else {
	        (None, first_name)
	    };

	    self.expect_kind(&TokenKind::LParen, "Awaited '(' after func name")?;
	    let mut params = Vec::new();
	    if !matches!(self.cur().kind, TokenKind::RParen) {
	        match self.advance().kind {
	            TokenKind::Ident(p) => params.push(p),
	            _ => return Err(format!("{}: Awaited arg in function", line)),
	        }
	        while self.match_kind(&TokenKind::Comma) {
	            match self.advance().kind {
	                TokenKind::Ident(p) => params.push(p),
	                _ => {
	                    return Err(format!(
	                        "{}: Awaited this args ','.",
	                        line
	                    ))
	                }
	            }
	        }
	    }
	    self.expect_kind(&TokenKind::RParen, "Mong đợi ')' kết thúc danh sách tham số")?;
	
	    let body = self.parse_block(&[TokenKind::End])?;
	    self.expect_kind(&TokenKind::End, "Mong đợi 'end' để kết thúc hàm")?;
	
	    Ok(Stmt::FuncDecl {
	        target,
	        name,
	        params,
	        body,
	        line,
	    })
	}

	fn parse_while(&mut self) -> Result<Stmt, String> {
        self.advance(); // 'while'
        let cond = self.parse_expr()?;
        self.expect_kind(&TokenKind::Do, "Awaited 'do' after 'while' condition")?;
        let body = self.parse_block(&[TokenKind::End])?;
        self.expect_kind(&TokenKind::End, "Awaited 'end' to close 'while'")?;
        Ok(Stmt::While { cond, body})
    }

    fn parse_for(&mut self) -> Result<Stmt, String> {
        let line = self.cur().line;
        self.advance(); // 'for'
        let var = match self.advance().kind {
            TokenKind::Ident(n) => n,
            _ => return Err(format!("{}: Awaited variable name after 'for'.", line)),
        };
        self.expect_kind(&TokenKind::Assign, "Awaited '=' after loop variable")?;
        let start = self.parse_expr()?;
        self.expect_kind(&TokenKind::Comma, "Awaited ',' after start value in 'for'")?;
        let end = self.parse_expr()?;
        let step = if self.match_kind(&TokenKind::Comma) {
            Some(self.parse_expr()?)
        } else {
            None
        };
        self.expect_kind(&TokenKind::Do, "Awaited 'do' in 'for' loop")?;
        let body = self.parse_block(&[TokenKind::End])?;
        self.expect_kind(&TokenKind::End, "Awaited 'end' to close 'for'")?;
        Ok(Stmt::For {
            var,
            start,
            end,
            step,
            body,
            line,
        })
    }

    fn parse_loop_until(&mut self) -> Result<Stmt, String> {
        self.advance(); // 'loop'
        let body = self.parse_block(&[TokenKind::Until])?;
        self.expect_kind(&TokenKind::Until, "Awaited 'until' at the end of 'loop'")?;
        let cond = self.parse_expr()?;
        Ok(Stmt::RepeatUntil { body, cond})
    }


	fn parse_postfix(&mut self, mut expr: Expr) -> Result<Expr, String> {
		while self.match_kind(&TokenKind::Dot) {
			let line = self.cur().line;
			let field = match self.advance().kind {
				TokenKind::Ident(name) => name,
				_ => return Err(format!("{}: Awaited property name after '.'.", line)),
			};

			if self.match_kind(&TokenKind::LParen) {
				let mut args = Vec::new();
				if !matches!(self.cur().kind, TokenKind::RParen) {
					args.push(self.parse_expr()?);
					while self.match_kind(&TokenKind::Comma) {
						args.push(self.parse_expr()?);
					}
				}
				self.expect_kind(&TokenKind::RParen, "Awaited ')' to close method call")?;
				expr = Expr::CallMethod {
					object: Box::new(expr),
					method: field,
					args,
					line,
				};
			} else {
				expr = Expr::GetAttr {
					object: Box::new(expr),
					field,
					line,
				};
			}
		}
		Ok(expr)
	}
}
