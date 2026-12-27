//! In-memory ISA. All target operands are source PCs, including the slow
//! edges of method sites. Resolve them with WordFunction::word_pc.
//! This is deliberately separate from the stable image wire format.
use crate::*;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WordOp {
    pub op: u8,
    pub a: u8,
    pub b: u8,
    pub c: u8,
    pub imm: i32,
}
const _: () = assert!(size_of::<WordOp>() == 8);

/// Wide operands retain the exact general operation.
pub type WordAux = Instruction;

#[derive(Debug)]
pub struct WordFunction<'a> {
    pub guards: Box<[(u32, SymbolId, Target)]>,
    pub ops: Box<[WordOp]>,
    pub aux: Box<[WordAux]>,
    /// Source PC per word plus a one-past-end sentinel. Lines, cleanup
    /// order, and handlers stay indexed by original PC, even within a word.
    pub pc_map: Box<[u32]>,
    pub lines: &'a [u32],
    pub handlers: &'a [Handler],
    pub sites: &'a [MethodSite],
    pub arguments: &'a [SiteArgument],
    pub paths: &'a [Path],
    /// Number of source frame registers, including wide operands.
    pub max_regs: u16,
    /// Slots before the outgoing window. Add outgoing_arg_slots in usize.
    pub frame_size: u16,
    pub outgoing_arg_slots: u16,
}

impl WordFunction<'_> {
    pub fn word_pc(&self, pc: Target) -> Option<usize> {
        self.pc_map.binary_search(&pc.0).ok()
    }
    pub fn source_range(&self, word: usize) -> std::ops::Range<usize> {
        self.pc_map[word] as usize..self.pc_map[word + 1] as usize
    }
}

impl WordOp {
    pub const fn new(op: WordOpcode, a: u8, b: u8, c: u8, imm: i32) -> Self {
        Self {
            op: op as u8,
            a,
            b,
            c,
            imm,
        }
    }
    pub fn encode(i: Instruction, aux: &mut Vec<WordAux>) -> Self {
        Self::compact(i).unwrap_or_else(|| {
            let index = aux.len();
            aux.push(i);
            Self::new(WordOpcode::Wide, 0, 0, 0, index as i32)
        })
    }
}

// One schema for encoding and checked expansion. Field positions count
// from bit zero of a, so 8 = b, 16 = c, 24 = imm. Never truncate a field.
macro_rules! schema {
    ($($name:ident { $($field:ident: $ty:ident @ $shift:literal / $width:literal),* })*)=>{
        #[repr(u8)]
        #[derive(Debug,Clone,Copy,PartialEq,Eq)]
        pub enum WordOpcode {
            $($name,)*
            Wide, FetchPropThis, AssignPropThis, FetchDimConst,
            IdentConstBranch, NotIdentConstBranch, CmpIntBranch,
            ConcatConst, AssignConcatConst, ReturnLocal, ReturnConst, ReturnInt, ReturnBool,
            CallThisMethod0, CallThisMethod1, CallThisMethod2,
            CallMethod0, CallMethod1, CallMethod2, CallMethod3,
            CallFramelessNative0, CallFramelessNative1, CallFramelessNative2, CallFramelessNative3,
            EchoTake, BinaryTake, ConcatConstLeft, AssignInt, MoveConst, SendCall, FetchBranchNull, FetchBranchNotNull,
        }
        impl WordOp {
            fn compact(i:Instruction)->Option<Self>{
                let (op,bits):(WordOpcode,u64)=match i{
                    $(Instruction::$name{$($field),*}=>{
                        $(let $field=$field.bits();
                        if $field >= (1u64 << $width){return None;})*
                        (WordOpcode::$name,0 $(| ($field << $shift))*)
                    },)*
                };
                Some(Self::new(op,bits as u8,(bits>>8) as u8,(bits>>16) as u8,(bits>>24) as i32))
            }
            /// Decode a non-fused instruction. Unknown tags and invalid
            /// discriminants fail closed.
            pub fn decode(self,aux:&[WordAux])->Option<Instruction>{
                if self.op==WordOpcode::ReturnNull as u8 && self.c!=0{return None;}
                let bits=self.a as u64 | (self.b as u64)<<8 | (self.c as u64)<<16 | (self.imm as u32 as u64)<<24;
                match self.op{
                    $(x if x==WordOpcode::$name as u8=>Some(Instruction::$name{
                        $($field:$ty::read((bits>>$shift)&((1u64<<$width)-1))?),*
                    }),)*
                    x if x==WordOpcode::Wide as u8=>aux.get(self.imm as u32 as usize).copied(),
                    _=>None,
                }
            }
        }
    }
}
type OptionalReg = Option<Reg>;
schema! {
    Nop {  }
    LoadInt { dst: Reg @ 0/8, value: i32 @ 24/32 }
    LoadNull { dst: Reg @ 0/8 }
    LoadBool { dst: Reg @ 0/8, value: bool @ 8/1 }
    Move { dst: Reg @ 0/8, src: Reg @ 8/8 }
    Assign { local: Reg @ 0/8, src: Reg @ 8/8 }
    AssignTake { local: Reg @ 0/8, src: Reg @ 8/8 }
    Clear { reg: Reg @ 0/8 }
    ClearSet { registers: RegisterSet @ 0/40 }
    UnsetLocal { local: Reg @ 0/8 }
    AppendLocal { local: Reg @ 0/8, src: Reg @ 8/8 }
    BuiltinUnary { dst: Reg @ 0/8, src: Reg @ 8/8, op: BuiltinUnary @ 24/32 }
    NamespacedBuiltin { dst: Reg @ 0/8, src: Reg @ 8/8, op: BuiltinUnary @ 24/32 }
    Unary { dst: Reg @ 0/8, src: Reg @ 8/8, op: UnaryOp @ 16/8 }
    Cast { dst: Reg @ 0/8, src: Reg @ 8/8, to: CastKind @ 16/8 }
    Binary { dst: Reg @ 0/8, lhs: Reg @ 8/8, rhs: Reg @ 16/8, op: BinaryOp @ 24/5 }
    BinaryInt { dst: Reg @ 0/8, lhs: Reg @ 8/8, op: BinaryOp @ 16/5, rhs: i32 @ 24/32 }
    BinaryBranch { lhs: Reg @ 0/8, rhs: Reg @ 8/8, op: BinaryOp @ 16/5, target: Target @ 24/32 }
    BinaryBranchIf { lhs: Reg @ 0/8, rhs: Reg @ 8/8, op: BinaryOp @ 16/5, target: Target @ 24/32 }
    BinaryIntBranch { lhs: Reg @ 0/8, op: BinaryOp @ 8/5, rhs: i32 @ 13/22, target: Target @ 35/21 }
    BinaryIntBranchIf { lhs: Reg @ 0/8, op: BinaryOp @ 8/5, rhs: i32 @ 13/22, target: Target @ 35/21 }
    AssignOp { local: Reg @ 0/8, src: Reg @ 8/8, op: BinaryOp @ 16/5 }
    AssignOpTake { local: Reg @ 0/8, src: Reg @ 8/8, op: BinaryOp @ 16/5 }
    IncDecLocal { dst: Reg @ 0/8, local: Reg @ 8/8, mode: IncDec @ 16/2 }
    IncLocalJump { local: Reg @ 0/8, delta: i8 @ 8/8, target: Target @ 24/32 }
    Jump { target: Target @ 24/32 }
    JumpIf { condition: Reg @ 0/8, target: Target @ 24/32 }
    JumpIfNot { condition: Reg @ 0/8, target: Target @ 24/32 }
    JumpIfNull { value: Reg @ 0/8, target: Target @ 24/32 }
    JumpIfNotNull { value: Reg @ 0/8, target: Target @ 24/32 }
    FetchProp { dst: Reg @ 0/8, object: Reg @ 8/8, mode: FetchMode @ 16/3, is_this: bool @ 19/1, path: PathId @ 24/32 }
    AssignProp { src: Reg @ 0/8, object: Reg @ 8/8, is_this: bool @ 16/1, path: PathId @ 24/32 }
    IncDecProp { dst: Reg @ 0/8, object: Reg @ 8/8, mode: IncDec @ 16/2, is_this: bool @ 18/1, path: PathId @ 24/32 }
    FetchIndex { dst: Reg @ 0/8, base: Reg @ 8/8, index: Reg @ 16/8, mode: FetchMode @ 24/3, path: PathId @ 27/29 }
    Fetch { dst: Reg @ 0/8, mode: FetchMode @ 8/3, path: PathId @ 24/32 }
    FetchThis { dst: Reg @ 0/8 }
    ThisOrNull { dst: Reg @ 0/8 }
    LoadConst { dst: Reg @ 0/8, once: bool @ 8/1, constant: ConstId @ 24/32 }
    AssignConst { local: Reg @ 0/8, constant: ConstId @ 24/32 }
    GuardBuiltin { function: SymbolId @ 0/24, call: Target @ 24/32 }
    New { class: SymbolId @ 24/32 }
    InitMethodCall { receiver: Reg @ 0/8, method: NameId @ 24/32 }
    InitStaticCall { class: SymbolId @ 0/23, binding: ClassBinding @ 23/1, method: SymbolId @ 24/32 }
    InitDynamicCall { callee: Reg @ 0/8 }
    StaticCall { class: Reg @ 0/8, method: Reg @ 8/8, binding: ClassBinding @ 16/1 }
    CallDirect { dst: Reg @ 0/8, args: Reg @ 8/8, count: u16 @ 16/6, result: CallResult @ 22/1, by_copy: bool @ 23/1, function: FunctionId @ 24/32 }
    CallMethod { dst: Reg @ 0/8, result: CallResult @ 8/1, site: MethodSiteId @ 24/32 }
    Call { dst: Reg @ 0/8, result: CallResult @ 8/1 }
    SendValue { src: Reg @ 0/8, of_call: bool @ 8/1 }
    SendTake { src: Reg @ 0/8, of_call: bool @ 8/1 }
    SendConst { constant: ConstId @ 24/32 }
    SendLocal { local: Reg @ 0/8 }
    ReceiveDefault { param: Reg @ 0/8, passed: Target @ 24/32 }
    CheckType { local: Reg @ 0/8, ty: TypeId @ 24/32 }
    Return { src: Reg @ 0/8 }
    ReturnNull {  }
    IterNext { value: Reg @ 0/8, iter: IterId @ 8/8, end: Target @ 24/32 }
    IterNextKeyed { key: Reg @ 0/8, value: Reg @ 8/8, iter: IterId @ 16/8, end: Target @ 24/32 }
    Clone { dst: Reg @ 0/8, src: Reg @ 8/8, with: OptionalReg @ 16/9 }
    NewArray { dst: Reg @ 0/8, capacity: u16 @ 8/16 }
    ArraySet { src: Reg @ 0/8, array: Reg @ 8/8, key: Reg @ 16/8 }
    ArrayPush { src: Reg @ 0/8, array: Reg @ 8/8 }
    ArrayKeyExists { dst: Reg @ 0/8, key: Reg @ 8/8, array: Reg @ 16/8 }
    InLiteralArray { dst: Reg @ 0/8, needle: Reg @ 8/8, strict: bool @ 16/1, haystack: ConstId @ 24/32 }
    AssignPath { src: Reg @ 0/8, path: PathId @ 24/32 }
    AssignPathFromLocal { dst: Reg @ 0/8, src: Reg @ 8/8, path: PathId @ 24/32 }
    AssignOpPath { dst: Reg @ 0/8, src: Reg @ 8/8, op: BinaryOp @ 16/5, path: PathId @ 24/32 }
    IncDecPath { dst: Reg @ 0/8, mode: IncDec @ 8/2, path: PathId @ 24/32 }
    UnsetPath { path: PathId @ 24/32 }
    InitCall { function: SymbolId @ 24/32 }
    CallNativeDirect { dst: Reg @ 0/8, args: Reg @ 8/8, count: u16 @ 16/6, result: CallResult @ 22/1, function: SymbolId @ 24/32 }
    SendPath { path: PathId @ 24/32 }
    BindGlobal { local: Reg @ 0/8, name: NameId @ 24/32 }
    MakeReference { dst: Reg @ 0/8, path: PathId @ 24/32 }
    FetchConstant { dst: Reg @ 0/8, constant: SymbolId @ 24/32 }
    FetchClassName { dst: Reg @ 0/8, class: SymbolId @ 24/32 }
    FetchClassConstant { dst: Reg @ 0/8, class: Reg @ 8/8, name: NameId @ 24/32 }
    FetchNamedClassConstant { dst: Reg @ 0/8, class: SymbolId @ 8/16, name: NameId @ 24/32 }
    InstanceOf { dst: Reg @ 0/8, src: Reg @ 8/8, class: SymbolId @ 24/32 }
    InstanceOfBranch { src: Reg @ 0/8, class: SymbolId @ 8/16, target: Target @ 24/32 }
    InstanceOfBranchIf { src: Reg @ 0/8, class: SymbolId @ 8/16, target: Target @ 24/32 }
    IterStart { src: Reg @ 0/8, iter: IterId @ 8/8, end: Target @ 24/32 }
    IterEnd { iter: IterId @ 0/8 }
    GeneratorStart {  }
    Yield { dst: Reg @ 0/8, key: OptionalReg @ 8/9, value: OptionalReg @ 17/9 }
    YieldFrom { dst: Reg @ 0/8, src: Reg @ 8/8 }
    GeneratorReturn { src: Reg @ 0/8 }
    AttributeDiagnostics {  }
    CheckReturn { source: Reg @ 0/8 }
    ReturnChecked { source: Reg @ 0/8 }
    FinallyCall { state: Reg @ 0/8, reason: FinallyEntry @ 8/8, target: Target @ 24/32 }
    FinallyReturn { state: Reg @ 0/8 }
    FinallyDiscard { state: Reg @ 0/8 }
    Throw { source: Reg @ 0/8 }
    DeclareClass { class: ClassId @ 24/32 }
    IssetLocal { dst: Reg @ 0/8, local: Reg @ 8/8 }
    IssetPath { dst: Reg @ 0/8, path: PathId @ 24/32 }
    BindReference { src: Reg @ 0/8, path: PathId @ 24/32 }
    BindDynamicGlobal { name: Reg @ 0/8 }
    BindStatic { local: Reg @ 0/8, variable: StaticId @ 8/8, initialized: Target @ 24/32 }
    InitStatic { local: Reg @ 0/8, src: Reg @ 8/8, variable: StaticId @ 16/8 }
    ArraySpread { src: Reg @ 0/8, array: Reg @ 8/8 }
    ArrayPushReference { src: Reg @ 0/8, array: Reg @ 8/8 }
    ArraySetReference { src: Reg @ 0/8, array: Reg @ 8/8, key: Reg @ 16/8 }
    IterStartReference { subject: Reg @ 0/8, iter: IterId @ 8/8, path: PathId @ 16/8, end: Target @ 24/32 }
    SendSpread { src: Reg @ 0/8 }
    NameArgument { name: NameId @ 24/32 }
    MakeCallable { dst: Reg @ 0/8 }
    ReturnReference { src: Reg @ 0/8 }
    ReturnMissing {  }
    DeclareFunction { function: FunctionId @ 24/32 }
    DeclareConstant { src: Reg @ 0/8, name: NameId @ 24/32 }
    Echo { src: Reg @ 0/8 }
    Include { dst: Reg @ 0/8, path: Reg @ 8/8, kind: IncludeKind @ 16/8 }
    Exit { src: Reg @ 0/8 }
    BeginSilence {  }
    EndSilence {  }
    Raise { detail: Reg @ 0/8, error: RuntimeError @ 8/8 }
    NewDynamic { class: Reg @ 0/8 }
    DynamicMethodCall { receiver: Reg @ 0/8, method: Reg @ 8/8 }
    DynamicInstanceOf { dst: Reg @ 0/8, source: Reg @ 8/8, class: Reg @ 16/8 }
    DynamicInstanceOfBranch { src: Reg @ 0/8, class: Reg @ 8/8, target: Target @ 24/32 }
    DynamicInstanceOfBranchIf { src: Reg @ 0/8, class: Reg @ 8/8, target: Target @ 24/32 }
    Capture { src: Reg @ 0/8, kind: CaptureKind @ 8/8 }
    MakeClosure { dst: Reg @ 0/8, binding: ClosureBinding @ 8/8, function: FunctionId @ 24/32 }
    FetchDynamicClassConstant { dst: Reg @ 0/8, class: Reg @ 8/8, name: Reg @ 16/8 }
    Eval { dst: Reg @ 0/8, source: Reg @ 8/8 }
    BuiltinFrame { dst: Reg @ 0/8, op: BuiltinFrame @ 8/40 }
    InitUserCallback { callback: Reg @ 0/8, arguments: CallbackArguments @ 8/8 }
    SendUserCallback { src: Reg @ 0/8, arguments: CallbackArguments @ 8/8 }
}
trait Field: Sized {
    fn bits(self) -> u64;
    fn read(value: u64) -> Option<Self>;
}
macro_rules! indices {
    ($($t:ident),*)=>{$(impl Field for $t{
        fn bits(self)->u64{self.0 as u64}
        fn read(value:u64)->Option<Self>{Some(Self(value.try_into().ok()?))}
    })*}
}
indices!(
    Reg,
    IterId,
    StaticId,
    Target,
    ConstId,
    FunctionId,
    MethodSiteId,
    ClassId,
    NameId,
    TypeId,
    SymbolId,
    PathId
);
macro_rules! scalar {
    ($t:ty,$u:ty) => {
        impl Field for $t {
            fn bits(self) -> u64 {
                self as $u as u64
            }
            fn read(value: u64) -> Option<Self> {
                Some(value as Self)
            }
        }
    };
}
scalar!(i32, u32);
scalar!(i8, u8);
scalar!(u16, u16);
impl Field for bool {
    fn bits(self) -> u64 {
        self as u64
    }
    fn read(value: u64) -> Option<Self> {
        Some(value != 0)
    }
}
impl Field for OptionalReg {
    fn bits(self) -> u64 {
        self.map_or(0, |r| r.bits() + 1)
    }
    fn read(value: u64) -> Option<Self> {
        Some(value.checked_sub(1).map(|v| Reg(v as u16)))
    }
}
impl Field for RegisterSet {
    fn bits(self) -> u64 {
        (self.first.bits() << 32) | self.others as u64
    }
    fn read(value: u64) -> Option<Self> {
        Some(Self {
            first: Reg((value >> 32) as u16),
            others: value as u32,
        })
    }
}
macro_rules! tags {
    ($t:ident: $($tag:ident),*)=>{impl Field for $t{
        fn bits(self)->u64{self as u64}
        fn read(value:u64)->Option<Self>{
            match value {
                $(x if x == Self::$tag as u64 => Some(Self::$tag),)*
                _=>None,
            }
        }
    }}
}
tags!(BinaryOp: Add, Subtract, Multiply, Divide, Modulo, Power, Concat, BitwiseAnd, BitwiseOr, BitwiseXor, ShiftLeft, ShiftRight, LogicalXor, Equal, NotEqual, Identical, NotIdentical, Less, LessEqual, Greater, GreaterEqual, Spaceship, Coalesce);

impl BinaryOp {
    /// Decode the five-bit operator field without expanding a whole instruction.
    #[inline]
    pub fn from_word_tag(tag: u8) -> Option<Self> {
        Self::read(u64::from(tag))
    }
}
tags!(UnaryOp: Plus, Negate, Not, BitwiseNot);
tags!(CastKind: Bool, Int, Float, String, Array, Object, Void);
tags!(IncDec: PreIncrement, PreDecrement, PostIncrement, PostDecrement);
tags!(FetchMode: Read, Quiet, Isset, Empty, Destructure);
tags!(IncludeKind: Include, IncludeOnce, Require, RequireOnce);
tags!(RuntimeError: UnhandledMatch);
tags!(ClassBinding: Forward, Explicit);
tags!(FinallyEntry: Fallthrough, Return, Break, Continue, Goto);
tags!(CaptureKind: Value, Reference, Quiet);
tags!(ClosureBinding: Bound, Static);
tags!(CallResult: Used, Discarded);
tags!(CallbackArguments: Positional, Array);
impl Field for BuiltinUnary {
    fn bits(self) -> u64 {
        match self {
            Self::Strlen => 0,
            Self::Count => 1,
            Self::Sizeof => 2,
            Self::IsResource => 3,
            Self::GetType => 4,
            Self::GetClass => 5,
            Self::Defined => 6,
            Self::ObjectId => 7,
            Self::StrToLower => 8,
            Self::TypeCheck(mask) => 9 + mask.0 as u64,
        }
    }
    fn read(value: u64) -> Option<Self> {
        Some(match value {
            0 => Self::Strlen,
            1 => Self::Count,
            2 => Self::Sizeof,
            3 => Self::IsResource,
            4 => Self::GetType,
            5 => Self::GetClass,
            6 => Self::Defined,
            7 => Self::ObjectId,
            8 => Self::StrToLower,
            v => Self::TypeCheck(TypeMask((v - 9).try_into().ok()?)),
        })
    }
}
impl Field for BuiltinFrame {
    fn bits(self) -> u64 {
        match self {
            Self::ArgumentCount => 0,
            Self::CalledClass => 1,
            Self::AssertionsDisabled => 2,
            Self::ArgumentsFrom(n) => 3 + n as u64,
        }
    }
    fn read(value: u64) -> Option<Self> {
        Some(match value {
            0 => Self::ArgumentCount,
            1 => Self::CalledClass,
            2 => Self::AssertionsDisabled,
            v => Self::ArgumentsFrom((v - 3).try_into().ok()?),
        })
    }
}

/// Runtime bindings are valid only while this namespace epoch is pinned.
/// Native IDs are dense indices in natives, each mapping to a unit symbol.
/// The loader must deopt before a symbol mutation, including reentrant PHP.
pub struct WordUnit<'a> {
    /// One shared pool for every constant operand in this unit.
    pub consts: &'a [Constant],
    pub functions: Box<[WordFunction<'a>]>,
    pub namespace_epoch: u64,
    pub natives: Box<[SymbolId]>,
}

impl<'a> WordUnit<'a> {
    /// Check once on entry or resumption. A mismatch requires general code.
    pub fn functions_at(&self, epoch: u64) -> Option<&[WordFunction<'a>]> {
        (epoch == self.namespace_epoch).then_some(&self.functions)
    }
}

pub const TAKE_B: i32 = 1 << 8;
pub const TAKE_C: i32 = 1 << 9;

impl WordOp {
    /// Reference semantics for fused instructions. Each emit advances the
    /// source PC, including on slow paths. In particular a TAKE is a release
    /// *after* success, never before a possibly throwing operand read.
    pub fn expand(
        self,
        sites: &[MethodSite],
        args: &[SiteArgument],
        natives: &[SymbolId],
        mut emit: impl FnMut(Instruction),
    ) -> Option<()> {
        use Instruction as I;
        use WordOpcode as W;
        let a = Reg(self.a.into());
        let b = Reg(self.b.into());
        let c = Reg(self.c.into());
        let imm = self.imm as u32;
        let constant = ConstId(imm);
        let is = |op: W| self.op == op as u8;
        let result = |flag: u8| {
            if flag == 0 {
                CallResult::Used
            } else {
                CallResult::Discarded
            }
        };
        match self.op {
            _ if is(W::ReturnLocal) => {
                if self.c != 0 {
                    emit(I::Move { dst: b, src: a });
                }
                emit(I::Return {
                    src: if self.c != 0 { b } else { a },
                });
            }
            _ if is(W::ReturnInt)
                || is(W::ReturnBool)
                || is(W::ReturnConst)
                || is(W::ReturnNull) =>
            {
                emit(if is(W::ReturnInt) {
                    I::LoadInt {
                        dst: b,
                        value: self.imm,
                    }
                } else if is(W::ReturnBool) {
                    I::LoadBool {
                        dst: b,
                        value: self.a != 0,
                    }
                } else if is(W::ReturnConst) {
                    I::LoadConst {
                        dst: b,
                        constant,
                        once: true,
                    }
                } else {
                    I::LoadNull { dst: b }
                });
                emit(I::Return { src: b });
            }
            _ if is(W::FetchPropThis) || is(W::AssignPropThis) => {
                if self.c & 16 != 0 {
                    emit(I::FetchThis { dst: b });
                }
                let path = PathId(imm);
                let is_this = self.c & 8 != 0;
                emit(if is(W::FetchPropThis) {
                    I::FetchProp {
                        dst: a,
                        object: b,
                        path,
                        mode: FetchMode::read((self.c & 7).into())?,
                        is_this,
                    }
                } else {
                    I::AssignProp {
                        object: b,
                        src: a,
                        path,
                        is_this,
                    }
                });
                if self.c & 32 != 0 {
                    emit(I::Clear { reg: b });
                }
            }
            _ if is(W::FetchDimConst) => {
                emit(I::LoadConst {
                    dst: c,
                    constant: ConstId(imm & 65535),
                    once: true,
                });
                emit(I::FetchIndex {
                    dst: a,
                    base: b,
                    index: c,
                    path: PathId(imm >> 19),
                    mode: FetchMode::read(((imm >> 16) & 7).into())?,
                });
            }
            _ if is(W::ConcatConst) || is(W::ConcatConstLeft) || is(W::AssignConcatConst) => {
                emit(I::LoadConst {
                    dst: c,
                    constant,
                    once: true,
                });
                let op = BinaryOp::Concat;
                emit(if is(W::AssignConcatConst) {
                    I::AssignOp {
                        op,
                        local: a,
                        src: c,
                    }
                } else if is(W::ConcatConstLeft) {
                    I::Binary {
                        op,
                        dst: a,
                        lhs: c,
                        rhs: b,
                    }
                } else {
                    I::Binary {
                        op,
                        dst: a,
                        lhs: b,
                        rhs: c,
                    }
                });
            }
            _ if is(W::EchoTake) => {
                emit(I::Echo { src: a });
                emit(I::Clear { reg: a });
            }
            _ if is(W::BinaryTake) => {
                emit(I::Binary {
                    op: BinaryOp::read((imm & 255).into())?,
                    dst: a,
                    lhs: b,
                    rhs: c,
                });
                match self.imm & (TAKE_B | TAKE_C) {
                    TAKE_B => emit(I::Clear { reg: b }),
                    TAKE_C => emit(I::Clear { reg: c }),
                    _ => {
                        let mut registers = RegisterSet::new(b.min(c));
                        if !registers.push(b.max(c)) {
                            return None;
                        }
                        emit(I::ClearSet { registers });
                    }
                }
            }
            _ if is(W::AssignInt) => {
                emit(I::LoadInt {
                    dst: b,
                    value: self.imm,
                });
                emit(I::Assign { local: a, src: b });
            }
            _ if is(W::MoveConst) => {
                emit(I::LoadConst {
                    dst: b,
                    constant,
                    once: true,
                });
                emit(I::Move { dst: a, src: b });
            }
            _ if is(W::SendCall) => {
                emit(if self.c & 2 == 0 {
                    I::SendValue {
                        src: b,
                        of_call: self.c & 1 != 0,
                    }
                } else {
                    I::SendTake {
                        src: b,
                        of_call: self.c & 1 != 0,
                    }
                });
                emit(I::Call {
                    dst: a,
                    result: result(self.c >> 2),
                });
            }
            _ if is(W::FetchBranchNull) || is(W::FetchBranchNotNull) => {
                emit(I::Fetch {
                    dst: a,
                    path: PathId(imm & 65535),
                    mode: FetchMode::read(self.b.into())?,
                });
                let target = Target(imm >> 16);
                emit(if is(W::FetchBranchNull) {
                    I::JumpIfNull { value: a, target }
                } else {
                    I::JumpIfNotNull { value: a, target }
                });
            }
            _ if is(W::IdentConstBranch) || is(W::NotIdentConstBranch) || is(W::CmpIntBranch) => {
                let op = BinaryOp::read((self.c & 31).into())?;
                let target = Target(imm >> 16);
                let yes = self.c & 32 != 0;
                let rhs = imm as i16 as i32;
                if self.c & 64 != 0 {
                    emit(if yes {
                        I::BinaryIntBranchIf {
                            op,
                            lhs: a,
                            rhs,
                            target,
                        }
                    } else {
                        I::BinaryIntBranch {
                            op,
                            lhs: a,
                            rhs,
                            target,
                        }
                    });
                } else {
                    emit(if is(W::CmpIntBranch) {
                        I::LoadInt { dst: b, value: rhs }
                    } else {
                        I::LoadConst {
                            dst: b,
                            constant: ConstId(imm & 65535),
                            once: true,
                        }
                    });
                    if self.c & 128 != 0 {
                        let dst = Reg((imm >> 24) as u16);
                        let target = Target((imm >> 16) & 255);
                        emit(I::Binary {
                            op,
                            dst,
                            lhs: a,
                            rhs: b,
                        });
                        emit(if yes {
                            I::JumpIf {
                                condition: dst,
                                target,
                            }
                        } else {
                            I::JumpIfNot {
                                condition: dst,
                                target,
                            }
                        });
                    } else {
                        emit(if yes {
                            I::BinaryBranchIf {
                                op,
                                lhs: a,
                                rhs: b,
                                target,
                            }
                        } else {
                            I::BinaryBranch {
                                op,
                                lhs: a,
                                rhs: b,
                                target,
                            }
                        });
                    }
                }
            }
            x if (W::CallThisMethod0 as u8..=W::CallMethod3 as u8).contains(&x) => {
                let site = MethodSiteId(imm);
                let info = sites.get(site.index())?;
                let receiver = info.receiver;
                let result = result(self.b);
                emit(I::CallMethod {
                    site,
                    dst: a,
                    result,
                });
                if info.this {
                    emit(I::FetchThis { dst: receiver });
                }
                emit(I::InitMethodCall {
                    receiver,
                    method: info.method,
                });
                for &arg in args.get(info.argument_range())? {
                    emit(match arg {
                        SiteArgument::Local(local) => I::SendLocal { local },
                        SiteArgument::Value(src) => I::SendValue {
                            src,
                            of_call: false,
                        },
                    });
                }
                if self.c != 0 {
                    emit(I::Clear { reg: receiver });
                }
                emit(I::Call { dst: a, result });
            }
            x if (W::CallFramelessNative0 as u8..=W::CallFramelessNative3 as u8).contains(&x) => {
                emit(I::CallNativeDirect {
                    function: *natives.get(imm as usize)?,
                    args: b,
                    count: (x - W::CallFramelessNative0 as u8).into(),
                    dst: a,
                    result: result(self.c),
                });
            }
            _ => return None,
        }
        Some(())
    }
}

impl WordFunction<'_> {
    /// Recreate the original stream, including guards elided under a pinned epoch.
    pub fn expand(&self, natives: &[SymbolId]) -> Option<Vec<Instruction>> {
        let mut out = Vec::with_capacity(self.lines.len());
        let mut guards = self.guards.iter().peekable();
        for (pc, &op) in self.ops.iter().enumerate() {
            let range = self.source_range(pc);
            if let Some(&(.., function, call)) = guards.next_if(|g| g.0 as usize == range.start) {
                out.push(Instruction::GuardBuiltin { function, call });
            }
            if op.op == WordOpcode::ReturnNull as u8 && op.c != 0 || op.op > WordOpcode::Wide as u8
            {
                op.expand(self.sites, self.arguments, natives, |i| out.push(i))?;
            } else {
                out.push(op.decode(&self.aux)?);
            }
            if out.len() != range.end {
                return None;
            }
        }
        Some(out)
    }
}
