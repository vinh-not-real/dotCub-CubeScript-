#[derive(Debug, Clone)]
pub enum Expr {
	Int(i64),
	Float(f64),
	Str(String),
	Bool(bool),
	Array(Vec<Expr>),
	Ident {
		name: String,
		line: usize,
	},
	Binary {
		left: Box<Expr>,
		op: String,
		right: Box<Expr>,
		line: usize,
	},
	Unary {
        op: String,
        expr: Box<Expr>,
        line: usize,
    },
	Call {
		callee: String,
		args: Vec<Expr>,
		line: usize,
	},
	GetAttr {
		object: Box<Expr>,
		field: String,
		line: usize,
	},
	CallMethod {
		object: Box<Expr>,
		method: String,
		args: Vec<Expr>,
		line: usize,
	},
}

#[derive(Debug, Clone)]
pub enum Stmt {
	VarDecl {
		name: String,
		type_name: Option<String>,
		expr: Option<Expr>,
		line: usize,
	},
	Assign {
		name: String,
		expr: Expr,
		line: usize,
	},
	If {
		branches: Vec<(Expr, Vec<Stmt>)>,
		else_stmts: Vec<Stmt>,
	},
	FuncDecl {
	target: Option<String>, // None => hàm thường, Some("ext") => hàm gắn vào ext
	name: String,
	params: Vec<String>,
	body: Vec<Stmt>,
	line: usize,
	},
	While {
		cond: Expr,
		body: Vec<Stmt>,
	},
	For {
		var: String,
		start: Expr,
		end: Expr,
		step: Option<Expr>,
		body: Vec<Stmt>,
		line: usize,
	},
	RepeatUntil {
		body: Vec<Stmt>,
		cond: Expr,
	},
	Return(Option<Expr>),
	ExprStmt(Expr),
}
