use super::script_scheduling::DocumentWriteCurrentScriptEventBehavior;
use super::*;
use crate::document_script_scheduler::{
    DocumentScriptExecutionLane, MainParserAsyncModuleAdmission, PageOwnedDocumentScriptWork,
};
use crate::frame_owner_model::MainDocumentScriptLoadDelayKind;
use crate::host::{ScriptEventKind, ScriptEventTask};
use crate::live_document_parser::LiveDocumentParserOwner;
use crate::parser::{
    DocumentStream, ParserPumpStep, ParserScriptHandoff, ParserYield, PreparedImportMap,
    PreparedImportMapSource,
};
use crate::planning::SharedScriptSourceLoad;
use crate::stylesheet_blocking::DocumentBlockingStylesheetSignature;
use crate::types::{ScriptKind, ScriptMode};
use html5ever::tree_builder::QuirksMode;
use moli_parser::{
    ParserDomMutation, ParserDomMutationConsumer, ParserDomReadConsumer,
    ParserElementCreationConsumer, ParserElementCreationRequest, ParserMutationEffectConsumer,
    ParserPumpOutcome,
};
use std::collections::HashSet;
use tracing::debug;
