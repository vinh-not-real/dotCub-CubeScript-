use std::collections::HashMap;
use std::fmt;
use std::io::{self, Write};

use crate::ast::{Expr, Stmt};

#[derive(Debug, Clone)]
pub enum Value {
	Int(i64),
	Float(f64),
	Str(String),
	Bool(bool),
	Null,
	Extension {
		name: String,
		exports: HashMap<String, Value>,
	},
	Function {
		params: Vec<String>,
		body: Vec<Stmt>,
	},
}

impl fmt::Display for Value {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			Value::Int(v) => write!(f, "{}", v),
			Value::Float(v) => write!(f, "{}", v),
			Value::Str(v) => write!(f, "{}", v),
			Value::Bool(v) => write!(f, "{}", v),
			Value::Null => write!(f, "null"),
			Value::Extension { name, .. } => write!(f, "<extension:{}>", name),
			Value::Function { .. } => write!(f, "<function>"),
		}
	}
}

enum ExecFlow {
	Continue,
	Return(Value),
}

pub struct Interpreter {
	env: HashMap<String, Value>,
}

impl Interpreter {
	pub fn new() -> Self {
		Self {
			env: HashMap::new(),
		}
	}

	fn parse_json_primitive(raw: &str, line: usize) -> Result<Value, String> {
	    let s = raw.trim();
	    if s.is_empty() {
	        return Err(format!("[ERROR|{}]: Empty JSON string", line));
	    }

	    if s == "true" {
	        return Ok(Value::Bool(true));
	    }
	    if s == "false" {
	        return Ok(Value::Bool(false));
	    }
	    if s == "null" {
	        return Ok(Value::Str("null".to_string())); // hoặc Value::Null nếu có
	    }

	    // Chuỗi JSON: "..."
	    if s.starts_with('"') && s.ends_with('"') && s.len() >= 2 {
	        let inner = &s[1..s.len() - 1];
	        let unescaped = inner
	            .replace("\\\"", "\"")
	            .replace("\\\\", "\\")
	            .replace("\\n", "\n")
	            .replace("\\r", "\r")
	            .replace("\\t", "\t");
	        return Ok(Value::Str(unescaped));
	    }

	    // Số nguyên hoặc số thực
	    if let Ok(i) = s.parse::<i64>() {
	        return Ok(Value::Int(i));
	    }
	    if let Ok(f) = s.parse::<f64>() {
	        if f.is_finite() {
	            return Ok(Value::Float(f));
	        }
	    }

	    Err(format!(
	        "[ERROR|{}]: Unsupported or invalid JSON value: {}",
	        line, s
	    ))
	}


	fn values_equal(a: &Value, b: &Value) -> bool {
		match (a, b) {
			(Value::Int(x), Value::Int(y)) => x == y,
			(Value::Float(x), Value::Float(y)) => x == y,
			(Value::Int(x), Value::Float(y)) => (*x as f64) == *y,
			(Value::Float(x), Value::Int(y)) => *x == (*y as f64),
			(Value::Str(x), Value::Str(y)) => x == y,
			(Value::Bool(x), Value::Bool(y)) => x == y,
			(Value::Null, Value::Null) => true,
			_ => false,
		}
	}

	fn prompt_line(prompt: &str) -> Result<String, String> {
		print!("{}", prompt);
		io::stdout().flush().map_err(|e| e.to_string())?;
		let mut buf = String::new();
		io::stdin().read_line(&mut buf).map_err(|e| e.to_string())?;
		Ok(buf)
	}

	fn parse_input_val(raw: &str) -> Value {
		let s = raw.trim();
		if s.eq_ignore_ascii_case("true") {
			return Value::Bool(true);
		}
		if s.eq_ignore_ascii_case("false") {
			return Value::Bool(false);
		}
		if let Ok(i) = s.parse::<i64>() {
			return Value::Int(i);
		}
		if let Ok(f) = s.parse::<f64>() {
			return Value::Float(f);
		}
		Value::Str(s.to_string())
	}

	fn apply_type(&self, val: Value, type_name: &Option<String>, line: usize) -> Result<Value, String> {
		match type_name.as_deref() {
			None => Ok(val),
			Some("Int") => match val {
				Value::Int(i) => Ok(Value::Int(i)),
				Value::Float(f) => Ok(Value::Int(f as i64)),
				_ => Err(format!("[ERROR|{}]: Can not force to int", line)),
			},
			Some("Float") => match val {
				Value::Float(f) => Ok(Value::Float(f)),
				Value::Int(i) => Ok(Value::Float(i as f64)),
				_ => Err(format!("[ERROR|{}]: can not force to float", line)),
			},
			Some("Bool") => match val {
				Value::Bool(b) => Ok(Value::Bool(b)),
				_ => Err(format!("[ERROR|{}]: can not force to Bool.", line)),
			},
			Some("String") => Ok(Value::Str(val.to_string())),
			Some(other) => Err(format!("[ERROR|{}]: type '{}' Dose not support yet", line, other)),
		}
	}

	pub fn run(&mut self, stmts: &[Stmt]) -> Result<Value, String> {
		match self.run_block(stmts)? {
			ExecFlow::Return(v) => Ok(v),
			ExecFlow::Continue => Ok(Value::Null),
		}
	}

	fn run_block(&mut self, stmts: &[Stmt]) -> Result<ExecFlow, String> {
		for stmt in stmts {
			match self.exec_stmt(stmt)? {
				ExecFlow::Continue => {}
				ret @ ExecFlow::Return(_) => return Ok(ret),
			}
		}
		Ok(ExecFlow::Continue)
	}

	fn find_cube_file(target: &str, line: usize) -> Result<std::path::PathBuf, String> {
		let file_name = if target.ends_with(".cube") {
			target.to_string()
		} else {
			format!("{}.cube", target)
		};
	
		let mut candidates: Vec<std::path::PathBuf> = vec![
			std::path::PathBuf::from(target),
			std::path::PathBuf::from(&file_name),
			std::path::PathBuf::from("./extensions").join(&file_name),
		];
	
		if let Ok(local_app_data) = std::env::var("LOCALAPPDATA") {
			if cfg!(target_os = "windows") {
				candidates.push(
					std::path::PathBuf::from(local_app_data)
						.join("dotcub")
						.join("extensions")
						.join(&file_name),
				);
			}
		}
	
		if let Ok(home) = std::env::var("HOME") {
			candidates.push(
				std::path::PathBuf::from(home)
					.join(".local/share/dotcub/extensions")
					.join(&file_name),
			);
		}
	
		candidates
			.into_iter()
			.find(|p| p.exists() && p.is_file())
			.ok_or_else(|| format!("[ERROR|{}]: Extension '{}' not found", line, target))
	}

	fn load_cube_module(&mut self, target: &str, expose_globals: bool, line: usize) -> Result<Value, String> {
		let mut exports = HashMap::new();

		if target == "time" || target == "time.cube" {
			exports.insert("name".to_string(), Value::Str("time".to_string()));
			exports.insert("version".to_string(), Value::Str("0.1.0".to_string()));
			if expose_globals {
				for (k, v) in &exports {
					self.env.insert(k.clone(), v.clone());
				}
			}
			return Ok(Value::Extension {
				name: "time".to_string(),
				exports,
			});
		}

		let path = Self::find_cube_file(target, line)?;
		let ext_code = std::fs::read_to_string(&path).map_err(|err| {
			format!(
				"[ERROR|{}]: Cannot read extension '{}': {}",
				line,
				path.display(),
				err
			)
		})?;

		let tokens = crate::lexer::tokenize(&ext_code)?;
		let stmts = crate::parser::Parser::new(tokens).parse_program()?;
		let mut sub_interp = Interpreter::new();
		let ret_val = sub_interp.run(&stmts)?;

		for (k, v) in sub_interp.env {
			exports.insert(k, v);
		}

		if let Value::Extension {
			exports: ret_exports,
			..
		} = ret_val
		{
			for (k, v) in ret_exports {
				exports.insert(k, v);
			}
		}

		if expose_globals {
			for (k, v) in &exports {
				self.env.insert(k.clone(), v.clone());
			}
		}

		Ok(Value::Extension {
			name: target.to_string(),
			exports,
		})
	}

	fn exec_stmt(&mut self, stmt: &Stmt) -> Result<ExecFlow, String> {
		match stmt {
			Stmt::VarDecl {
				name,
				type_name,
				expr,
				line,
			} => {
				let raw_val = match expr {
					Some(e) => self.eval_expr(e)?,
					None => Value::Null,
				};
				let typed = self.apply_type(raw_val, type_name, *line)?;
				self.env.insert(name.clone(), typed);
				Ok(ExecFlow::Continue)
			}
			Stmt::Assign { name, expr, line } => {
				let val = self.eval_expr(expr)?;
				if let Some(existing) = self.env.get(name) {
					let checked = match existing {
						Value::Int(_) => self.apply_type(val, &Some("Int".to_string()), *line)?,
						Value::Float(_) => self.apply_type(val, &Some("Float".to_string()), *line)?,
						Value::Bool(_) => self.apply_type(val, &Some("Bool".to_string()), *line)?,
						_ => val,
					};
					self.env.insert(name.clone(), checked);
				} else {
					self.env.insert(name.clone(), val);
				}
				Ok(ExecFlow::Continue)
			}
			Stmt::If {
				branches,
				else_stmts,
			} => {
				for (cond, body) in branches {
					let cond_val = self.eval_expr(cond)?;
					let truthy = match cond_val {
						Value::Bool(b) => b,
						Value::Int(i) => i != 0,
						Value::Null => false,
						_ => true,
					};
					if truthy {
						return self.run_block(body);
					}
				}
				if !else_stmts.is_empty() {
					return self.run_block(else_stmts);
				}
				Ok(ExecFlow::Continue)
			}
			Stmt::FuncDecl {
				target,
				name,
				params,
				body,
				line,
			} => {
				let func_val = Value::Function {
					params: params.clone(),
					body: body.clone(),
				};
				match target {
					None => {
						self.env.insert(name.clone(), func_val);
					}
					Some(ext_name) => {
						let existing = self.env.get(ext_name).cloned().unwrap_or(Value::Null);
						match existing {
							Value::Extension {
								name: ext_label,
								mut exports,
							} => {
								exports.insert(name.clone(), func_val);
								self.env.insert(
									ext_name.clone(),
									Value::Extension {
										name: ext_label,
										exports,
									},
								);
							}
							Value::Null => {
								let mut exports = HashMap::new();
								exports.insert(name.clone(), func_val);
								self.env.insert(
									ext_name.clone(),
									Value::Extension {
										name: ext_name.clone(),
										exports,
									},
								);
							}
							_ => {
								return Err(format!(
									"[ERROR|{}]: '{}' is not an Extension",
									line, ext_name
								));
							}
						}
					}
				}
				Ok(ExecFlow::Continue)
			}
			Stmt::Return(expr_opt) => {
				let val = match expr_opt {
					Some(e) => self.eval_expr(e)?,
					None => Value::Null,
				};
				Ok(ExecFlow::Return(val))
			}
			Stmt::ExprStmt(expr) => {
				self.eval_expr(expr)?;
				Ok(ExecFlow::Continue)
			}
			Stmt::While { cond, body } => {
				while {
					let val = self.eval_expr(cond)?;
					Self::value_is_truthy(&val)
				} {
					match self.run_block(body)? {
						ExecFlow::Continue => {}
						ret @ ExecFlow::Return(_) => return Ok(ret),
					}
				}
				Ok(ExecFlow::Continue)
			}

			Stmt::For {
				var,
				start,
				end,
				step,
				body,
				line,
			} => {
				let s_val = match self.eval_expr(start)? {
					Value::Int(i) => i,
					_ => return Err(format!("[ERROR|{}]: 'for' start must be Int", line)),
				};
				let e_val = match self.eval_expr(end)? {
					Value::Int(i) => i,
					_ => return Err(format!("[ERROR|{}]: 'for' end must be Int", line)),
				};
				let step_val = match step {
					Some(st_expr) => match self.eval_expr(st_expr)? {
						Value::Int(i) => i,
						_ => return Err(format!("[ERROR|{}]: 'for' step must be Int", line)),
					},
					None => 1,
				};

				if step_val == 0 {
					return Err(format!("[ERROR|{}]: 'for' step cannot be 0", line));
				}

				let mut cur = s_val;
				if step_val > 0 {
					while cur <= e_val {
						self.env.insert(var.clone(), Value::Int(cur));
						match self.run_block(body)? {
							ExecFlow::Continue => {}
							ret @ ExecFlow::Return(_) => return Ok(ret),
						}
						cur += step_val;
					}
				} else {
					while cur >= e_val {
						self.env.insert(var.clone(), Value::Int(cur));
						match self.run_block(body)? {
							ExecFlow::Continue => {}
							ret @ ExecFlow::Return(_) => return Ok(ret),
						}
						cur += step_val;
					}
				}
				Ok(ExecFlow::Continue)
			}
			Stmt::RepeatUntil { body, cond } => {
				loop {
					match self.run_block(body)? {
						ExecFlow::Continue => {}
						ret @ ExecFlow::Return(_) => return Ok(ret),
					}
					let val = self.eval_expr(cond)?;
					if Self::value_is_truthy(&val) {
						break;
					}
				}
				Ok(ExecFlow::Continue)
			}
		}
	}

	fn call_user_function(
		&self,
		params: &[String],
		body: &[Stmt],
		args: &[Expr],
		extra_env: Option<&HashMap<String, Value>>,
	) -> Result<Value, String> {
		let mut arg_vals = Vec::with_capacity(args.len());
		let mut eval_interp = Interpreter {
			env: self.env.clone(),
		};
		for arg in args {
			arg_vals.push(eval_interp.eval_expr(arg)?);
		}

		let mut fn_env = self.env.clone();
		if let Some(ext_exports) = extra_env {
			for (k, v) in ext_exports {
				fn_env.insert(k.clone(), v.clone());
			}
		}
		for (p, v) in params.iter().zip(arg_vals.into_iter()) {
			fn_env.insert(p.clone(), v);
		}

		let mut fn_interp = Interpreter { env: fn_env };
		match fn_interp.run_block(body)? {
			ExecFlow::Return(ret_val) => Ok(ret_val),
			ExecFlow::Continue => Ok(Value::Null),
		}
	}

	fn eval_expr(&mut self, expr: &Expr) -> Result<Value, String> {
		match expr {
			Expr::Int(i) => Ok(Value::Int(*i)),
			Expr::Float(f) => Ok(Value::Float(*f)),
			Expr::Str(s) => Ok(Value::Str(s.clone())),
			Expr::Bool(b) => Ok(Value::Bool(*b)),
			Expr::Ident { name, line } => self
				.env
				.get(name)
				.cloned()
				.ok_or_else(|| format!("[ERROR|{}]: Variable '{}' Dose not create yet.", line, name)),
			Expr::Binary {
				left,
				op,
				right,
				line,
			} => {
				if op == "and" {
					let l = self.eval_expr(left)?;
					if !Self::value_is_truthy(&l) {
						return Ok(Value::Bool(false));
					}
					let r = self.eval_expr(right)?;
					return Ok(Value::Bool(Self::value_is_truthy(&r)));
				}
				if op == "or" {
					let l = self.eval_expr(left)?;
					if Self::value_is_truthy(&l) {
						return Ok(Value::Bool(true));
					}
					let r = self.eval_expr(right)?;
					return Ok(Value::Bool(Self::value_is_truthy(&r)));
				}

				let l = self.eval_expr(left)?;
				let r = self.eval_expr(right)?;
				match op.as_str() {
					"==" => Ok(Value::Bool(Self::values_equal(&l, &r))),
					"!=" => Ok(Value::Bool(!Self::values_equal(&l, &r))),
					".." => Ok(Value::Str(format!("{}{}", l, r))),
					"<" | ">" | "<=" | ">=" => {
						Ok(Value::Bool(Self::eval_ord(l, r, op.as_str(), *line)?))
					}
					"+" => match (l, r) {
						(Value::Int(a), Value::Int(b)) => Ok(Value::Int(a + b)),
						(Value::Float(a), Value::Float(b)) => Ok(Value::Float(a + b)),
						(Value::Int(a), Value::Float(b)) => Ok(Value::Float(a as f64 + b)),
						(Value::Float(a), Value::Int(b)) => Ok(Value::Float(a + b as f64)),
						_ => Err(format!("[ERROR|{}]: can not plus this both value", line)),
					},
					"-" => match (l, r) {
						(Value::Int(a), Value::Int(b)) => Ok(Value::Int(a - b)),
						(Value::Float(a), Value::Float(b)) => Ok(Value::Float(a - b)),
						(Value::Int(a), Value::Float(b)) => Ok(Value::Float(a as f64 - b)),
						(Value::Float(a), Value::Int(b)) => Ok(Value::Float(a - b as f64)),
						_ => Err(format!("[ERROR|{}]: can not minus this both value", line)),
					},
					"*" => match (l, r) {
						(Value::Int(a), Value::Int(b)) => Ok(Value::Int(a * b)),
						(Value::Float(a), Value::Float(b)) => Ok(Value::Float(a * b)),
						(Value::Int(a), Value::Float(b)) => Ok(Value::Float(a as f64 * b)),
						(Value::Float(a), Value::Int(b)) => Ok(Value::Float(a * b as f64)),
						_ => Err(format!("[ERROR|{}]: Can not multiple this both value", line)),
					},
					"/" => match (l, r) {
						(Value::Int(a), Value::Int(b)) => {
							if b == 0 {
								return Err(format!("[ERROR|{}]: Divine by 0", line));
							}
							Ok(Value::Int(a / b))
						}
						(Value::Float(a), Value::Float(b)) => {
							if b == 0.0 {
								return Err(format!("[ERROR|{}]: Divine by 0", line));
							}
							Ok(Value::Float(a / b))
						}
						(Value::Int(a), Value::Float(b)) => Ok(Value::Float(a as f64 / b)),
						(Value::Float(a), Value::Int(b)) => Ok(Value::Float(a / b as f64)),
						_ => Err(format!("[ERROR|{}]: Can not divine this both value", line)),
					},
					_ => Err(format!("[ERROR|{}]: math operator '{}' dose not support yet", line, op)),
				}
			}
			Expr::Array(items) => {
				let mut out = Vec::with_capacity(items.len());
				for item in items {
					out.push(self.eval_expr(item)?);
				}
				let joined = out
					.into_iter()
					.map(|v| v.to_string())
					.collect::<Vec<_>>()
					.join(", ");
				Ok(Value::Str(format!("[{}]", joined)))
			}
			Expr::GetAttr {
				object,
				field,
				line,
			} => {
				let val = self.eval_expr(object)?;
				match val {
					Value::Extension { name, exports } => exports.get(field).cloned().ok_or_else(|| {
						format!(
							"[ERROR|{}]: Extension '{}' does not export '{}'",
							line, name, field
						)
					}),
					_ => Err(format!(
						"[ERROR|{}]: Cannot access property '{}' on non-extension value",
						line, field
					)),
				}
			}
			Expr::CallMethod {
				object,
				method,
				args,
				line,
			} => {
				let obj_val = self.eval_expr(object)?;
				match obj_val {
					Value::Extension { name, exports } => {
						match exports.get(method) {
							Some(Value::Function { params, body }) => {
								self.call_user_function(params, body, args, Some(&exports))
							}
							Some(other) => Ok(other.clone()),
							None => Err(format!(
								"[ERROR|{}]: Extension '{}' does not have '{}'",
								line, name, method
							)),
						}
					}
					_ => Err(format!(
						"[ERROR|{}]: Cannot call '{}' on non-extension value",
						line, method
					)),
				}
			}
			Expr::Unary { op, expr, line } => {
				let val = self.eval_expr(expr)?;
				match op.as_str() {
					"not" => Ok(Value::Bool(!Self::value_is_truthy(&val))),
					_ => Err(format!("[ERROR|{}]: unary operator '{}' not supported", line, op)),
				}
			}
			Expr::Call {
				callee,
				args,
				line,
			} => self.eval_builtin(callee, args, *line),
		}
	}

	fn value_is_truthy(val: &Value) -> bool {
		match val {
			Value::Bool(b) => *b,
			Value::Int(i) => *i != 0,
			Value::Float(f) => *f != 0.0,
			Value::Null => false,
			_ => true,
		}
	}

	fn eval_ord(l: Value, r: Value, op: &str, line: usize) -> Result<bool, String> {
		let cmp = match (l, r) {
			(Value::Int(a), Value::Int(b)) => a.cmp(&b),
			(Value::Float(a), Value::Float(b)) => {
				a.partial_cmp(&b).ok_or_else(|| format!("[ERROR|{}]: Cannot compare NaN", line))?
			}
			(Value::Int(a), Value::Float(b)) => (a as f64)
				.partial_cmp(&b)
				.ok_or_else(|| format!("[ERROR|{}]: Cannot compare NaN", line))?,
			(Value::Float(a), Value::Int(b)) => a
				.partial_cmp(&(b as f64))
				.ok_or_else(|| format!("[ERROR|{}]: Cannot compare NaN", line))?,
			_ => {
				return Err(format!(
					"[ERROR|{}]: Operator '{}' only supports Int or Float",
					line, op
				))
			}
		};

		Ok(match op {
			"<" => cmp.is_lt(),
			">" => cmp.is_gt(),
			"<=" => cmp.is_le(),
			">=" => cmp.is_ge(),
			_ => unreachable!(),
		})
	}

	fn run_external_cmd(
		program: &str,
		args: &[String],
		line: usize,
	) -> Result<Value, String> {
		let output = std::process::Command::new(program)
			.args(args)
			.output()
			.map_err(|e| format!("[ERROR|{}]: Failed to run '{}': {}", line, program, e))?;

		if !output.status.success() {
			let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
			let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
			let detail = if !stderr.is_empty() { stderr } else { stdout };
			return Err(format!(
				"[ERROR|{}]: '{}' exited with status {}: {}",
				line, program, output.status, detail
			));
		}

		Ok(Value::Str(
			String::from_utf8_lossy(&output.stdout).trim_end().to_string(),
		))
	}


	fn eval_builtin(&mut self, name: &str, args: &[Expr], line: usize) -> Result<Value, String> {
		match name {
			"print" => {
				let mut out = Vec::with_capacity(args.len());
				for arg in args {
					out.push(self.eval_expr(arg)?.to_string());
				}
				println!("{}", out.join(" "));
				Ok(Value::Null)
			}
			"runPyScript" => {
				if args.len() != 1 {
					return Err(format!("[ERROR|{}]: runPyScript need exactly 1 argument", line));
				}
				let input_str = self.eval_expr(&args[0])?.to_string();
				if std::path::Path::new(&input_str).exists() {
					Self::run_external_cmd("python3", &[input_str], line)
				} else {
					Self::run_external_cmd("python3", &["-c".to_string(), input_str], line)
				}
			}
			"runRsScript" => {
				if args.len() != 1 {
					return Err(format!("[ERROR|{}]: runRsScript need exactly 1 argument", line));
				}
				let input_str = self.eval_expr(&args[0])?.to_string();
				let stamp = std::time::SystemTime::now()
					.duration_since(std::time::UNIX_EPOCH)
					.map(|d| d.as_nanos())
					.unwrap_or(0);
				let tmp_rs = std::env::temp_dir().join(format!("dotcub_rs_{}_{}.rs", std::process::id(), stamp));
				let tmp_bin = std::env::temp_dir().join(format!("dotcub_rs_{}_{}", std::process::id(), stamp));

				let src_path = if std::path::Path::new(&input_str).exists() {
					std::path::PathBuf::from(&input_str)
				} else {
					std::fs::write(&tmp_rs, input_str.as_bytes())
						.map_err(|e| format!("[ERROR|{}]: Cannot write temp Rust file: {}", line, e))?;
					tmp_rs.clone()
				};

				let compile = Self::run_external_cmd(
					"rustc",
					&[
						src_path.to_string_lossy().to_string(),
						"-o".to_string(),
						tmp_bin.to_string_lossy().to_string(),
					],
					line,
				);
				if tmp_rs.exists() {
					let _ = std::fs::remove_file(&tmp_rs);
				}
				compile?;

				let run_res = Self::run_external_cmd(&tmp_bin.to_string_lossy(), &[], line);
				if tmp_bin.exists() {
					let _ = std::fs::remove_file(&tmp_bin);
				}
				run_res
			}
			"runCpScript" => {
				if args.len() != 1 {
					return Err(format!("[ERROR|{}]: runCpScript need exactly 1 argument", line));
				}
				let input_str = self.eval_expr(&args[0])?.to_string();
				let stamp = std::time::SystemTime::now()
					.duration_since(std::time::UNIX_EPOCH)
					.map(|d| d.as_nanos())
					.unwrap_or(0);
				let tmp_cpp = std::env::temp_dir().join(format!("dotcub_cpp_{}_{}.cpp", std::process::id(), stamp));
				let tmp_bin = std::env::temp_dir().join(format!("dotcub_cpp_{}_{}", std::process::id(), stamp));

				let src_path = if std::path::Path::new(&input_str).exists() {
					std::path::PathBuf::from(&input_str)
				} else {
					std::fs::write(&tmp_cpp, input_str.as_bytes())
						.map_err(|e| format!("[ERROR|{}]: Cannot write temp C++ file: {}", line, e))?;
					tmp_cpp.clone()
				};

				let compile = Self::run_external_cmd(
					"g++",
					&[
						src_path.to_string_lossy().to_string(),
						"-o".to_string(),
						tmp_bin.to_string_lossy().to_string(),
					],
					line,
				);
				if tmp_cpp.exists() {
					let _ = std::fs::remove_file(&tmp_cpp);
				}
				compile?;

				let run_res = Self::run_external_cmd(&tmp_bin.to_string_lossy(), &[], line);
				if tmp_bin.exists() {
					let _ = std::fs::remove_file(&tmp_bin);
				}
				run_res
			}
			"sendConsole" => {
				let msg = if !args.is_empty() {
					self.eval_expr(&args[0])?.to_string()
				} else {
					String::new()
				};
				let level = if args.len() >= 2 {
					self.eval_expr(&args[1])?.to_string()
				} else {
					"INFO".to_string()
				};
				println!("[{}]: {}", level, msg);
				Ok(Value::Null)
			}
			"input" | "callInput" => {
				if args.is_empty() {
					return Err(format!(
						"[ERROR|{}]: input/callInput need least 1 agrument",
						line
					));
				}
				let prompt = self.eval_expr(&args[0])?.to_string();
				if args.len() >= 2 {
					match &args[1] {
						Expr::Ident { name, .. } => {
							let raw = Self::prompt_line(&prompt)?;
							let val = Self::parse_input_val(&raw);
							self.env.insert(name.clone(), val.clone());
							return Ok(val);
						}
						Expr::Array(targets) => {
							let raw = Self::prompt_line(&prompt)?;
							let val = Self::parse_input_val(&raw);
							for target in targets {
								if let Expr::Ident { name, line: t_line } = target {
									let typed = if let Some(existing) = self.env.get(name) {
										match existing {
											Value::Int(_) => self.apply_type(
												val.clone(),
												&Some("Int".to_string()),
												*t_line,
											)?,
											Value::Float(_) => self.apply_type(
												val.clone(),
												&Some("Float".to_string()),
												*t_line,
											)?,
											Value::Bool(_) => self.apply_type(
												val.clone(),
												&Some("Bool".to_string()),
												*t_line,
											)?,
											_ => val.clone(),
										}
									} else {
										val.clone()
									};
									self.env.insert(name.clone(), typed);
								}
							}
							return Ok(val);
						}
						_ => {}
					}
				}
				let raw = Self::prompt_line(&prompt)?;
				Ok(Self::parse_input_val(&raw))
			}
			"getExtention" | "require" => {
				if args.len() != 1 {
					return Err(format!("[ERROR|{}]: {} need 1 argument", line, name));
				}
				let target = self.eval_expr(&args[0])?.to_string();
				self.load_cube_module(&target, false, line)
			}
			"useExt" => {
				if args.len() != 1 {
					return Err(format!("[ERROR|{}]: useExt need 1 argument", line));
				}
				let target = self.eval_expr(&args[0])?.to_string();
				// Đưa ra global nếu muốn gọi như script thường, đồng thời vẫn trả về Extension
				self.load_cube_module(&target, true, line)
			}

			"typeOf" => {
				if args.len() != 1 {
					return Err(format!("[ERROR|{}]: typeOf need exactly 1 argument", line));
				}
				let val = self.eval_expr(&args[0])?;
				let t = match val {
					Value::Int(_) => "Int",
					Value::Float(_) => "Float",
					Value::Str(_) => "String",
					Value::Bool(_) => "Bool",
					Value::Null => "Null",
					Value::Extension { .. } => "Extension",
					Value::Function { .. } => "Function",
				};
				Ok(Value::Str(t.to_string()))
			}
			"len" => {
				if args.len() != 1 {
					return Err(format!("[ERROR|{}]: len need exactly 1 argument", line));
				}
				let s = self.eval_expr(&args[0])?.to_string();
				Ok(Value::Int(s.chars().count() as i64))
			}
			"abs" => {
				if args.len() != 1 {
					return Err(format!("[ERROR|{}]: abs need exactly 1 argument", line));
				}
				match self.eval_expr(&args[0])? {
					Value::Int(i) => Ok(Value::Int(i.abs())),
					Value::Float(f) => Ok(Value::Float(f.abs())),
					_ => Err(format!("[ERROR|{}]: abs only accepts Int or Float", line)),
				}
			}
			"wait" => {
				if args.len() != 1 {
					return Err(format!("[ERROR|{}]: wait need exactly 1 argument", line));
				}
				let secs = match self.eval_expr(&args[0])? {
					Value::Int(i) => i as f64,
					Value::Float(f) => f,
					_ => return Err(format!("[ERROR|{}]: wait only accepts Int or Float", line)),
				};
				if secs < 0.0 || secs.is_nan() || secs.is_infinite() {
					return Err(format!(
						"[ERROR|{}]: wait duration must be a valid non-negative number",
						line
					));
				}
				std::thread::sleep(std::time::Duration::from_secs_f64(secs));
				Ok(Value::Null)
			}
			"sum" => {
				if args.is_empty() {
					return Err(format!("[ERROR|{}]: sum needs at least 1 argument", line));
				}

				let mut has_float = false;
				let mut int_acc: i64 = 0;
				let mut float_acc: f64 = 0.0;

				for arg in args {
					match self.eval_expr(arg)? {
						Value::Int(i) => {
							if has_float {
								float_acc += i as f64;
							} else {
								int_acc = int_acc
									.checked_add(i)
									.ok_or_else(|| format!("[ERROR|{}]: Integer overflow in sum", line))?;
							}
						}
						Value::Float(f) => {
							if !has_float {
								float_acc = int_acc as f64;
								has_float = true;
							}
							float_acc += f;
						}
						_ => {
							return Err(format!(
								"[ERROR|{}]: sum only accepts Int or Float arguments",
								line
							));
						}
					}
				}

				if has_float {
					Ok(Value::Float(float_acc))
				} else {
					Ok(Value::Int(int_acc))
				}
			}
			"osName" => {
				if !args.is_empty() {
					return Err(format!("[ERROR|{}]: osName takes no arguments", line));
				}
				Ok(Value::Str(std::env::consts::OS.to_string()))
			}
			"osArch" => {
				if !args.is_empty() {
					return Err(format!("[ERROR|{}]: osArch takes no arguments", line));
				}
				Ok(Value::Str(std::env::consts::ARCH.to_string()))
			}
			"osEnv" => {
				if args.len() != 1 {
					return Err(format!("[ERROR|{}]: osEnv expects 1 argument", line));
				}
				let key = match self.eval_expr(&args[0])? {
					Value::Str(s) => s,
					_ => {
						return Err(format!(
							"[ERROR|{}]: osEnv argument must be a String",
							line
						));
					}
				};
				match std::env::var(&key) {
					Ok(val) => Ok(Value::Str(val)),
					Err(_) => Ok(Value::Null), // đổi thành Value::Str(String::new()) nếu ngôn ngữ chưa có Null
				}
			}
			"osCwd" => {
				if !args.is_empty() {
					return Err(format!("[ERROR|{}]: osCwd takes no arguments", line));
				}
				let cwd = std::env::current_dir()
					.map_err(|e| format!("[ERROR|{}]: Cannot get current directory: {}", line, e))?;
				Ok(Value::Str(cwd.display().to_string()))
			}
			"osTempDir" => {
				if !args.is_empty() {
					return Err(format!("[ERROR|{}]: osTempDir takes no arguments", line));
				}
				Ok(Value::Str(std::env::temp_dir().display().to_string()))
			}
			"osExec" => {
				if args.len() != 1 {
					return Err(format!("[ERROR|{}]: osExec expects 1 argument", line));
				}

				let cmd = match self.eval_expr(&args[0])? {
					Value::Str(s) => s,
					_ => {
						return Err(format!(
							"[ERROR|{}]: osExec argument must be a String",
							line
						));
					}
				};

				let output = if cfg!(target_os = "windows") {
					std::process::Command::new("cmd")
						.args(["/C", &cmd])
						.output()
				} else {
					std::process::Command::new("sh")
						.args(["-c", &cmd])
						.output()
				}
				.map_err(|e| format!("[ERROR|{}]: Failed to execute command: {}", line, e))?;

				if !output.status.success() {
					let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
					let code = output.status.code().unwrap_or(-1);
					return Err(format!(
						"[ERROR|{}]: Command exited with status {}: {}",
						line, code, stderr
					));
				}

				let stdout = String::from_utf8_lossy(&output.stdout)
					.trim_end_matches(&['\r', '\n'][..])
					.to_string();
				Ok(Value::Str(stdout))
			}
			"jsonStringify" => {
				if args.len() != 1 {
					return Err(format!("[ERROR|{}]: jsonStringify expects 1 argument", line));
				}

				let val = self.eval_expr(&args[0])?;
				let json_str = match val {
					Value::Str(s) => {
						let escaped = s
							.replace('\\', "\\\\")
							.replace('"', "\\\"")
							.replace('\n', "\\n")
							.replace('\r', "\\r")
							.replace('\t', "\\t");
						format!("\"{}\"", escaped)
					}
					Value::Int(i) => i.to_string(),
					Value::Float(f) => {
						if !f.is_finite() {
							return Err(format!(
								"[ERROR|{}]: Cannot serialize non-finite float to JSON",
								line
							));
						}
						f.to_string()
					}
					Value::Bool(b) => b.to_string(),
					_ => {
						return Err(format!(
							"[ERROR|{}]: Unsupported value type for jsonStringify",
							line
						));
					}
				};

				Ok(Value::Str(json_str))
			}
			"jsonParse" => {
				if args.len() != 1 {
					return Err(format!("[ERROR|{}]: jsonParse expects 1 argument", line));
				}
				let raw = match self.eval_expr(&args[0])? {
					Value::Str(s) => s,
					_ => {
						return Err(format!(
							"[ERROR|{}]: jsonParse argument must be a String",
							line
						));
					}
				};
				Self::parse_json_primitive(&raw, line)
			}
			_ => {
				if let Some(Value::Function { params, body }) = self.env.get(name).cloned() {
					self.call_user_function(&params, &body, args, None)
				} else {
					Err(format!(
						"[ERROR|{}]: yet, function '{}' Dose not exists yet",
						line, name
					))
				}
			}
		}
	}
}
