#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        document_script_scheduler::ParserDeferredScriptStartAction,
        frame_owner_model::{
            DocumentId, DocumentLoadDelayTokenId, FrameDocumentTaskOwner, FrameSchedulerLaneId,
            LocalWindowId,
        },
        parser::HtmlParser,
        planning::{PreparedScript, ScriptFetchMetadata, ScriptSource},
        types::{ScriptKind, ScriptMode, ScriptSourceKind},
    };
    use url::Url;

    fn prepared_script(
        node_id: DomHandle,
        kind: ScriptKind,
        mode: ScriptMode,
        url: Url,
    ) -> PreparedScript {
        PreparedScript {
            position: node_id.index(),
            node_id,
            kind,
            mode,
            source_kind: ScriptSourceKind::External,
            fetch_metadata: ScriptFetchMetadata::default(),
            source: ScriptSource::External,
            url: url.clone(),
            base_url: url.clone(),
            initiator_url: url,
            host_script_handle: None,
        }
    }

    #[test]
    fn root_document_parser_is_owned_by_shared_open_session() {
        let document_url = Url::parse("https://document-write.test/root-owner.html").unwrap();
        let document =
            HtmlParser::SCRIPTING_ENABLED.parse(document_url, "<!doctype html>".to_owned());
        let mut runtime = DocumentRuntime::new(&document);

        runtime.start_root_document_parser_stream();

        let parser = runtime
            .root_document_parser
            .as_ref()
            .expect("root replacement parser session");
        assert_eq!(parser.lifetime(), DocumentParserLifetime::Open);
        assert_eq!(parser.run_state(), DocumentParserRunState::Ready);
        assert_eq!(
            parser.finish_request_state(),
            crate::live_document_parser::DocumentParserFinishRequestState::NotRequested
        );
    }

    #[test]
    #[should_panic(expected = "document.write external-script load id space exhausted")]
    fn document_write_external_script_load_ids_never_wrap() {
        let document_url = Url::parse("https://document-write.test/load-id.html").unwrap();
        let document =
            HtmlParser::SCRIPTING_ENABLED.parse(document_url, "<!doctype html>".to_owned());
        let mut runtime = DocumentRuntime::new(&document);
        runtime.next_document_write_external_script_load_id = u64::MAX;

        let _ = runtime.allocate_document_write_external_script_load_id();
    }

    #[test]
    fn document_write_deferred_handoff_claims_parser_pending_before_start() {
        for (index, (html, kind, mode)) in [
            (
                "<!doctype html><script defer src='/classic.js'></script>",
                ScriptKind::Classic,
                ScriptMode::Defer,
            ),
            (
                "<!doctype html><script type='module' src='/module.js'></script>",
                ScriptKind::Module,
                ScriptMode::ModuleDefer,
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let document_url = Url::parse("https://document-write.test/page.html").unwrap();
            let document =
                HtmlParser::SCRIPTING_ENABLED.parse(document_url.clone(), html.to_owned());
            let node = document.script_handles()[0];
            let mut runtime = DocumentRuntime::new(&document);
            let script = prepared_script(node, kind, mode, document_url);
            let owner = FrameDocumentTaskOwner::new(
                FrameSchedulerLaneId(1),
                LocalWindowId(2),
                DocumentId(3),
            );

            let start = runtime
                .accept_main_parser_deferred_script(
                    owner,
                    script,
                    None,
                    Some("UTF-8"),
                    HashSet::new(),
                    DocumentLoadDelayTokenId(index as u64 + 1),
                )
                .expect("parser-deferred handoff should establish PendingScript ownership");
            let (accepted_owner, _, action) = start.into_parts();

            assert_eq!(accepted_owner, owner);
            assert!(matches!(
                (kind, action),
                (
                    ScriptKind::Classic,
                    ParserDeferredScriptStartAction::ClassicSource(_)
                ) | (
                    ScriptKind::Module,
                    ParserDeferredScriptStartAction::ModuleGraph(_)
                )
            ));
            assert!(
                runtime
                    .pop_parser_owned_pre_domcontentloaded_action()
                    .is_none(),
                "parser-deferred acceptance must not create broad page-owned execution work"
            );
        }
    }
}
