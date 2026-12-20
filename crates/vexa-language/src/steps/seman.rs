use std::sync::atomic::{AtomicUsize, Ordering};

use crate::steps::parser::{Op, Statement, Type};

pub struct FunctionSignature {
    id: usize,
    args: Vec<Type>,
    return_type: Type,
}

impl FunctionSignature {
    pub fn new(args: Vec<Type>, return_type: Type) -> Self {
        static COUNTER: AtomicUsize = AtomicUsize::new(1);

        Self {
            id: COUNTER.fetch_add(1, Ordering::Relaxed),
            args,
            return_type,
        }
    }
}

pub enum TypedExpr {
    U8(u8),
    U64(u64),
    Variable(usize), // .0 - Variable ID
    Op(Box<TypedExpr>, Op, Box<TypedExpr>, Type),
    FuncCall(usize, Vec<TypedExpr>),
}

pub enum TypedStatement {
    FunctionDeclaration(),
    VariableDeclaration(),
    ExprStatement(TypedExpr),
    ReturnStatement(TypedExpr),
}

pub struct TypedAstFull {
    function_signature: Vec<FunctionSignature>,
    asts: Vec<TypedStatement>,
}

impl TypedAstFull {
    pub fn new() -> Self {
        Self {
            function_signature: vec![],
            asts: vec![],
        }
    }

    pub fn add_func_sig(&mut self, args: Vec<Type>, return_type: Type) {
        self.function_signature
            .push(FunctionSignature::new(args, return_type));
    }
}

pub fn semantic_analysis(asts: &[Statement]) -> TypedAstFull {
    let mut typed_ast_full = TypedAstFull::new();

    // Pass 1 - get all function signatures
    for ast in asts {
        match ast {
            Statement::FunctionDeclaration {
                name: _,
                args,
                body: _,
                return_type,
            } => {
                typed_ast_full.add_func_sig(
                    args.iter().map(|x| x.0).collect::<Vec<Type>>(),
                    *return_type,
                );
            }
            _ => unreachable!(),
        }
    }

    for ast in asts {
        typed_ast_full.asts.push(analyze(ast, &typed_ast_full));
    }

    typed_ast_full
}

fn analyze(ast: &Statement, typed_ast_full: &TypedAstFull) -> TypedStatement {
    todo!()
}
