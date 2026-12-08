#[derive(Debug, Clone)]
pub struct ScriptRun {
    node_id: NodeId,
    kind: ScriptKind,
    mode: ScriptMode,
    source_kind: ScriptSourceKind,
    url: Url,
    outcome: ScriptRunOutcome,
}

impl ScriptRun {
    pub fn executed(
        node_id: NodeId,
        kind: ScriptKind,
        mode: ScriptMode,
        source_kind: ScriptSourceKind,
        url: Url,
    ) -> Self {
        Self {
            node_id,
            kind,
            mode,
            source_kind,
            url,
            outcome: ScriptRunOutcome::Executed,
        }
    }

    pub fn skipped(
        node_id: NodeId,
        kind: ScriptKind,
        mode: ScriptMode,
        source_kind: ScriptSourceKind,
        url: Url,
        reason: ScriptSkipReason,
    ) -> Self {
        Self {
            node_id,
            kind,
            mode,
            source_kind,
            url,
            outcome: ScriptRunOutcome::Skipped(reason),
        }
    }

    pub fn failed(
        node_id: NodeId,
        kind: ScriptKind,
        mode: ScriptMode,
        source_kind: ScriptSourceKind,
        url: Url,
        message: String,
    ) -> Self {
        Self {
            node_id,
            kind,
            mode,
            source_kind,
            url,
            outcome: ScriptRunOutcome::Failed(message),
        }
    }

    pub fn node_id(&self) -> NodeId {
        self.node_id
    }

    pub fn kind(&self) -> ScriptKind {
        self.kind
    }

    pub fn mode(&self) -> ScriptMode {
        self.mode
    }

    pub fn source_kind(&self) -> ScriptSourceKind {
        self.source_kind
    }

    pub fn url(&self) -> &Url {
        &self.url
    }

    pub fn outcome(&self) -> &ScriptRunOutcome {
        &self.outcome
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum JsValueSnapshot {
    Undefined,
    Null,
    Bool(bool),
    Number(f64),
    String(String),
    Unsupported(String),
}

impl JsValueSnapshot {
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Self::Bool(value) => Some(*value),
            _ => None,
        }
    }

    pub fn as_number(&self) -> Option<f64> {
        match self {
            Self::Number(value) => Some(*value),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::String(value) | Self::Unsupported(value) => Some(value),
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
pub enum ScriptRunOutcome {
    Executed,
    Skipped(ScriptSkipReason),
    Failed(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScriptKind {
    Classic,
    Module,
    ImportMap,
    DataBlock,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScriptMode {
    Normal,
    Defer,
    ModuleDefer,
    InOrder,
    ImportMapInOrder,
    ModuleInOrder,
    Async,
}

impl ScriptMode {
    pub fn is_defer_like(self) -> bool {
        matches!(self, Self::Defer | Self::ModuleDefer)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScriptSourceKind {
    Inline,
    External,
}

impl ScriptSourceKind {
    pub fn from_script_src(src: &Option<String>) -> Self {
        if src.is_some() {
            Self::External
        } else {
            Self::Inline
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScriptSkipReason {
    NotInMainDocument,
    AlreadyStarted,
    ScriptExecutionDisabled,
    EmptyInlineScript,
    NoModule,
    ModuleNotSupported,
    ImportMapNotSupported,
    UnsupportedType(String),
}

