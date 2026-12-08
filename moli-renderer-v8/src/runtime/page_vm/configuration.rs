/// Environment configuration shared across all `PageVm` construction paths.
///
/// Groups the script-visible CDP/network tunables forwarded to the underlying
/// `ScriptVm`. Runtime scheduling hooks live in [`PageVmRuntimeHooks`] so
/// environment setup does not grow owner-loop wiring fields.
#[derive(Clone)]
pub(crate) struct PageVmEnvConfig {
    pub(crate) root_frame_id: Option<String>,
    pub(crate) main_document_commit: Option<super::RendererMainDocumentCommit>,
    pub(crate) top_level_storage_key: Option<moli_storage_key::MoliStorageKey>,
    pub(crate) web_storage: crate::RendererWebStorageHandles,
    pub(crate) document_start_scripts: Vec<DocumentStartScript>,
    #[cfg(feature = "devtools-protocol")]
    pub(crate) runtime_bindings: Vec<crate::protocol_types::RuntimeBindingRegistration>,
    #[cfg(feature = "devtools-protocol")]
    pub(crate) runtime_inspector_session_restore_snapshots:
        Vec<RendererInspectorSessionRestoreSnapshot>,
    pub(crate) runtime_isolated_worlds: Vec<crate::protocol_types::RuntimeIsolatedWorldDefinition>,
    pub(crate) permission_overrides: Vec<crate::protocol_types::PermissionOverrideRegistration>,
    pub(crate) extra_http_headers: moli_fetch::RequestHeaders,
    pub(crate) navigator_identity: moli_browser_profile::BrowserIdentityProfile,
    pub(crate) document_policy_container: crate::document_runtime::DocumentPolicyContainer,
    pub(crate) document_default_language: Option<String>,
    pub(crate) document_last_modified: Option<f64>,
    pub(crate) document_settings: moli_page_types::DocumentSettings,
    pub(crate) network_offline: bool,
    pub(crate) blocked_url_patterns: Vec<String>,
    pub(crate) indexed_db_manager: Option<crate::context_bootstrap::WeakIndexedDbManager>,
    pub(crate) storage_bucket_store: Option<crate::context_bootstrap::SharedStorageBucketStore>,
    pub(crate) fetch_subresource_interception_enabled: bool,
    pub(crate) fetch_subresource_interception_resource_type: Option<crate::SubresourceResourceType>,
    pub(crate) layout_configuration: moli_page_types::LayoutConfiguration,
    pub(crate) wpt_extensions_enabled: bool,
    pub(crate) navigation_bootstrap_entry: Option<crate::native_bridge::NavigationHistoryEntrySeed>,
    pub(crate) reserved_service_worker_client_id:
        Option<crate::service_worker_runtime::ServiceWorkerClientId>,
}

impl PageVmEnvConfig {
    #[cfg(feature = "devtools-protocol")]
    fn inspector_protocol_configurations(
        &self,
    ) -> BTreeMap<DevToolsSessionKey, RendererInspectorProtocolConfiguration> {
        self.runtime_inspector_session_restore_snapshots
            .iter()
            .filter(|restore| restore.protocol_configuration.requires_restore())
            .map(|restore| {
                (
                    DevToolsSessionKey::from_wire_session_id(
                        restore
                            .inspector_session_id
                            .as_deref()
                            .filter(|id| !id.is_empty()),
                    ),
                    restore.protocol_configuration.clone(),
                )
            })
            .collect()
    }

    pub(crate) fn apply_navigation_response_headers(
        &mut self,
        final_url: &Url,
        headers: &[(String, Vec<u8>)],
    ) {
        self.document_policy_container =
            crate::document_runtime::DocumentPolicyContainer::from_navigation_response_headers(
                headers, final_url,
            )
            .with_content_security_policy_bypass(
                self.document_settings.bypass_content_security_policy,
            );
        self.apply_main_document_commit_referrer();
        debug_assert!(
            self.document_policy_container
                .navigation_response_frame_ancestors_check(
                    final_url,
                    crate::document_runtime::DocumentNavigationEmbeddingContext::TopLevel,
                )
                .has_no_violations(),
            "a top-level navigation response cannot violate frame-ancestors"
        );
        self.document_default_language =
            crate::document_language::document_default_language_from_headers(headers);
        self.document_last_modified =
            crate::document_last_modified::document_last_modified_from_headers(headers);
    }

    pub(crate) fn apply_main_document_commit_referrer(&mut self) {
        if let Some(referrer) = self
            .main_document_commit
            .as_ref()
            .and_then(|commit| commit.document_referrer.as_ref())
        {
            self.document_policy_container.document_referrer = referrer.clone();
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum AuxiliaryEnvironmentApply {
    Navigation,
    InheritedNavigation,
    InitialRealm,
    Adoption,
}

/// Runtime wiring for a live `PageVm`.
///
/// Keep this separate from [`PageVmEnvConfig`]: env config describes the page
/// environment that scripts observe, while hooks describe how the outer render
/// owner schedules and wakes the page.
#[derive(Clone)]
pub(crate) struct PageVmRuntimeHooks {
    owner_wake: Option<RendererOwnerWakeSender>,
    page_creation_progress: Option<super::RendererPageCreationProgress>,
    javascript_dialog_runtime: RendererJavaScriptDialogRuntime,
    resource_task_runner: Option<crate::network::RendererResourceTaskRunner>,
    pub(crate) browser_context_runtime: super::RendererBrowserContextRuntime,
    document_lifecycle: Option<RendererDocumentLifecycleJournalHandle>,
    document_lifecycle_install: PageVmDocumentLifecycleInstall,
    web_mcp_navigation: Option<moli_page_types::RendererWebMcpNavigation>,
    renderer_document_isolate_allocator: Option<RendererDocumentIsolateAllocator>,
    renderer_page_script_environment: Option<crate::script_vm::RendererPageScriptEnvironment>,
    renderer_document_isolate_reservation: Option<RendererDocumentIsolateReservation>,
    prepared_renderer_document_isolate_bootstrap:
        Option<Rc<std::cell::RefCell<Option<RendererDocumentIsolateBootstrap>>>>,
    reused_initial_window: Option<Rc<std::cell::RefCell<Option<ScriptVm>>>>,
    renderer_document_isolate_mode: PageVmRendererDocumentIsolateMode,
    #[cfg(test)]
    // Standalone PageVm fixtures have no outer Browser/NavigationEngine root,
    // so the hooks retain their explicitly created context owner. Fixtures
    // supplied with an external context leave this empty; their caller owns it.
    _standalone_browser_context_owner: Option<Rc<super::RendererBrowserContextRuntimeOwner>>,
    #[cfg(test)]
    // A few low-level PageVm factories construct a standalone request client
    // before returning the PageVm itself. Retain that exact owner beside the
    // hooks so the cloned request handle cannot outlive its semantic runtime.
    // Production PageVms leave this empty because their BrowserContext owns
    // the registered resource runtime.
    _standalone_request_client_owner: Option<Rc<crate::network::ResourceRequestClientOwner>>,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
enum PageVmDocumentLifecycleInstall {
    #[default]
    ReuseOrCreateInitial,
    CrossDocumentCommit,
}

#[derive(Clone, Default)]
enum PageVmRendererDocumentIsolateMode {
    #[default]
    RequireOwnerReservation,
    #[cfg(test)]
    StandaloneWithoutOwnerReservationTest {
        residence: crate::page_task_queue::RendererPageTaskTestResidence,
    },
}

#[cfg(test)]
impl Default for PageVmRuntimeHooks {
    fn default() -> Self {
        Self::standalone_base_for_test()
    }
}

struct PageVmRendererDocumentIsolateBootstrap {
    renderer_document_isolate_bootstrap: RendererDocumentIsolateBootstrap,
}

impl PageVmRuntimeHooks {
    pub(in crate::runtime) fn with_web_mcp_navigation(
        mut self,
        id: Option<moli_page_types::RendererWebMcpNavigation>,
    ) -> Self {
        self.web_mcp_navigation = id;
        self
    }
    #[cfg(test)]
    fn standalone_base_for_test() -> Self {
        let owner = Rc::new(super::RendererBrowserContextRuntime::new());
        let browser_context_runtime = owner.handle();
        Self::bind_standalone_browser_context_owner_for_test(&browser_context_runtime);
        Self {
            owner_wake: None,
            page_creation_progress: None,
            javascript_dialog_runtime: RendererJavaScriptDialogRuntime::default(),
            resource_task_runner: None,
            browser_context_runtime,
            document_lifecycle: None,
            document_lifecycle_install: PageVmDocumentLifecycleInstall::default(),
            web_mcp_navigation: None,
            renderer_document_isolate_allocator: None,
            renderer_page_script_environment: None,
            renderer_document_isolate_reservation: None,
            prepared_renderer_document_isolate_bootstrap: None,
            reused_initial_window: None,
            renderer_document_isolate_mode: PageVmRendererDocumentIsolateMode::default(),
            _standalone_browser_context_owner: Some(owner),
            _standalone_request_client_owner: None,
        }
    }

    pub(crate) fn owner_wake(&self) -> Option<RendererOwnerWakeSender> {
        self.owner_wake.clone()
    }

    pub(crate) fn resource_task_runner(
        &self,
    ) -> Option<crate::network::RendererResourceTaskRunner> {
        self.resource_task_runner.clone()
    }

    #[cfg(test)]
    /// Builds a low-level test PageVm with a private document isolate.
    ///
    /// This deliberately bypasses renderer-owner reservation and therefore
    /// must not be used as evidence for production owner wiring, shared
    /// document-isolate attachment, or reservation drop behavior.
    pub(crate) fn standalone_without_owner_reservation_for_test() -> Self {
        let residence = crate::page_task_queue::RendererPageTaskTestResidence::new(None);
        let mut hooks = Self::standalone_base_for_test();
        hooks.resource_task_runner = Some(residence.resource_task_runner());
        hooks.renderer_document_isolate_mode =
            PageVmRendererDocumentIsolateMode::StandaloneWithoutOwnerReservationTest { residence };
        hooks
    }

    #[cfg(test)]
    /// Builds a low-level test PageVm whose production typed sources publish
    /// readiness through the supplied final owner-wake route.
    pub(crate) fn standalone_with_owner_wake_without_owner_reservation_for_test(
        owner_wake: RendererOwnerWakeSender,
    ) -> Self {
        let mut hooks = Self::standalone_base_for_test();
        let residence =
            crate::page_task_queue::RendererPageTaskTestResidence::new(Some(owner_wake.clone()));
        hooks.owner_wake = Some(owner_wake);
        hooks.resource_task_runner = Some(residence.resource_task_runner());
        hooks.renderer_document_isolate_mode =
            PageVmRendererDocumentIsolateMode::StandaloneWithoutOwnerReservationTest { residence };
        hooks
    }

    #[cfg(test)]
    /// Builds the same owner-woken standalone fixture while preserving the
    /// caller's browser-context runtime. ServiceWorker and SharedWorker tests
    /// use this to connect their real browser-context producers to the Page's
    /// typed task routes instead of a parallel test queue.
    pub(crate) fn standalone_with_owner_wake_and_browser_context_without_owner_reservation_for_test(
        owner_wake: RendererOwnerWakeSender,
        browser_context_runtime: super::RendererBrowserContextRuntime,
    ) -> Self {
        Self::bind_standalone_browser_context_owner_for_test(&browser_context_runtime);
        let residence =
            crate::page_task_queue::RendererPageTaskTestResidence::new(Some(owner_wake.clone()));
        Self {
            javascript_dialog_runtime: RendererJavaScriptDialogRuntime::default(),
            owner_wake: Some(owner_wake),
            page_creation_progress: None,
            resource_task_runner: Some(residence.resource_task_runner()),
            browser_context_runtime,
            renderer_document_isolate_mode:
                PageVmRendererDocumentIsolateMode::StandaloneWithoutOwnerReservationTest {
                    residence,
                },
            document_lifecycle: None,
            document_lifecycle_install: PageVmDocumentLifecycleInstall::default(),
            web_mcp_navigation: None,
            renderer_document_isolate_allocator: None,
            renderer_page_script_environment: None,
            renderer_document_isolate_reservation: None,
            prepared_renderer_document_isolate_bootstrap: None,
            reused_initial_window: None,
            _standalone_request_client_owner: None,
            _standalone_browser_context_owner: None,
        }
    }

    #[cfg(test)]
    fn bind_standalone_browser_context_owner_for_test(
        browser_context_runtime: &super::RendererBrowserContextRuntime,
    ) {
        // A production BrowserContext runtime is attached to exactly one
        // renderer owner before any SharedWorker can be launched. This
        // standalone executor has no RendererOwnerHandle, so model that
        // prerequisite explicitly at the fixture boundary. Individual worker
        // tests must not install ad-hoc owner identities after launch.
        browser_context_runtime.set_shared_worker_owner_local_host_id(
            super::RendererOwnerLocalHostId::new_for_testing(1),
        );
    }

    pub(crate) fn with_owner_wake(
        owner_wake: RendererOwnerWakeSender,
        browser_context_runtime: super::RendererBrowserContextRuntime,
    ) -> Self {
        Self {
            javascript_dialog_runtime: RendererJavaScriptDialogRuntime::default(),
            owner_wake: Some(owner_wake),
            page_creation_progress: None,
            resource_task_runner: Some(
                crate::network::RendererResourceTaskRunner::from_current_tokio()
                    .expect("renderer owner must install its resource task runner"),
            ),
            browser_context_runtime,
            document_lifecycle: None,
            document_lifecycle_install: PageVmDocumentLifecycleInstall::ReuseOrCreateInitial,
            web_mcp_navigation: None,
            renderer_document_isolate_allocator: None,
            renderer_page_script_environment: None,
            renderer_document_isolate_reservation: None,
            prepared_renderer_document_isolate_bootstrap: None,
            reused_initial_window: None,
            renderer_document_isolate_mode:
                PageVmRendererDocumentIsolateMode::RequireOwnerReservation,
            #[cfg(test)]
            _standalone_browser_context_owner: None,
            #[cfg(test)]
            _standalone_request_client_owner: None,
        }
    }

    pub(crate) fn with_page_creation_progress(
        mut self,
        page_creation_progress: super::RendererPageCreationProgress,
    ) -> Self {
        self.page_creation_progress = Some(page_creation_progress);
        self
    }

    pub(crate) fn set_page_creation_phase(&self, phase: super::RendererPageCreationPhase) {
        if let Some(progress) = &self.page_creation_progress {
            progress.set_phase(phase);
        }
    }

    pub(crate) fn with_renderer_document_isolate_allocator(
        mut self,
        allocator: RendererDocumentIsolateAllocator,
    ) -> Self {
        self.renderer_document_isolate_allocator = Some(allocator);
        self
    }

    pub(crate) fn with_prepared_renderer_document_isolate(
        mut self,
        bootstrap: RendererDocumentIsolateBootstrap,
        reservation: RendererDocumentIsolateReservation,
    ) -> Result<Self> {
        anyhow::ensure!(
            reservation.is_active(),
            "prepared renderer document isolate reservation is no longer active"
        );
        let environment = bootstrap
            .renderer_page_script_environment()
            .ok_or_else(|| {
                anyhow::anyhow!(
                    "prepared renderer document isolate is missing its Page environment"
                )
            })?;
        self.renderer_page_script_environment = Some(environment);
        self.renderer_document_isolate_reservation = Some(reservation);
        self.prepared_renderer_document_isolate_bootstrap =
            Some(Rc::new(std::cell::RefCell::new(Some(bootstrap))));
        Ok(self)
    }

    pub(in crate::runtime) fn with_auxiliary_page_bootstrap(
        mut self,
        bootstrap: RendererDocumentIsolateBootstrap,
        reservation: RendererDocumentIsolateReservation,
    ) -> Self {
        assert!(reservation.is_active());
        self.renderer_page_script_environment = Some(
            bootstrap
                .renderer_page_script_environment()
                .expect("staged auxiliary bootstrap must retain its Page environment"),
        );
        self.renderer_document_isolate_reservation = Some(reservation);
        self.prepared_renderer_document_isolate_bootstrap =
            Some(Rc::new(std::cell::RefCell::new(Some(bootstrap))));
        self
    }

    fn for_cross_document_commit(mut self) -> Self {
        self.document_lifecycle_install = PageVmDocumentLifecycleInstall::CrossDocumentCommit;
        self
    }

    #[cfg(test)]
    fn standalone_page_task_residence(
        &self,
    ) -> Option<&crate::page_task_queue::RendererPageTaskTestResidence> {
        match &self.renderer_document_isolate_mode {
            PageVmRendererDocumentIsolateMode::RequireOwnerReservation => None,
            PageVmRendererDocumentIsolateMode::StandaloneWithoutOwnerReservationTest {
                residence,
            } => Some(residence),
        }
    }

    fn install_document_lifecycle(
        &mut self,
        page_id: PageId,
    ) -> Result<(
        RendererDocumentLifecycleJournalHandle,
        RendererDocumentLifecycleIdentity,
    )> {
        let journal = self
            .document_lifecycle
            .clone()
            .unwrap_or_else(|| RendererDocumentLifecycleJournalHandle::new_initial(page_id));
        let identity = match self.document_lifecycle_install {
            PageVmDocumentLifecycleInstall::ReuseOrCreateInitial => journal.identity(),
            PageVmDocumentLifecycleInstall::CrossDocumentCommit => journal
                .start_cross_document()
                .map_err(|transition| {
                anyhow::anyhow!(
                    "renderer document lifecycle rejected cross-document install: {transition:?}"
                )
            })?,
        };
        anyhow::ensure!(
            identity.document.page_id == page_id,
            "renderer document lifecycle page identity does not match PageVm"
        );
        self.document_lifecycle = Some(journal.clone());
        self.document_lifecycle_install = PageVmDocumentLifecycleInstall::ReuseOrCreateInitial;
        Ok((journal, identity))
    }

    fn has_renderer_page_script_environment(&self) -> bool {
        self.renderer_page_script_environment.is_some()
    }

    fn create_renderer_document_isolate_bootstrap(
        &mut self,
        page_runtime_task_source: crate::page_task_queue::PageRuntimeTaskSource,
    ) -> Result<PageVmRendererDocumentIsolateBootstrap> {
        if let Some(prepared) = self.prepared_renderer_document_isolate_bootstrap.take() {
            let bootstrap = prepared.borrow_mut().take().ok_or_else(|| {
                anyhow::anyhow!("prepared renderer document isolate was already consumed")
            })?;
            let environment = self
                .renderer_page_script_environment
                .as_ref()
                .ok_or_else(|| {
                    anyhow::anyhow!("prepared renderer document isolate lost its Page environment")
                })?;
            anyhow::ensure!(
                environment.page_runtime_task_source().identity_key()
                    == page_runtime_task_source.identity_key(),
                "prepared renderer document isolate did not retain its Page runtime task source"
            );
            return Ok(PageVmRendererDocumentIsolateBootstrap {
                renderer_document_isolate_bootstrap: bootstrap,
            });
        }
        if let Some(environment) = self.renderer_page_script_environment.as_ref() {
            anyhow::ensure!(
                self.renderer_document_isolate_allocator.is_some(),
                "page script environment requires a renderer owner allocator"
            );
            anyhow::ensure!(
                environment.page_runtime_task_source().identity_key()
                    == page_runtime_task_source.identity_key(),
                "replacement PageVm did not retain its page runtime task source"
            );
            let renderer_document_isolate_bootstrap =
                environment.bootstrap_replacement_document_isolate()?;
            return Ok(PageVmRendererDocumentIsolateBootstrap {
                renderer_document_isolate_bootstrap,
            });
        }
        match (
            &self.renderer_document_isolate_allocator,
            &self.renderer_document_isolate_mode,
        ) {
            (Some(allocator), _) => {
                let (renderer_document_isolate_bootstrap, reservation) =
                    allocator.reserve_renderer_document_isolate(page_runtime_task_source)?;
                self.renderer_page_script_environment =
                    renderer_document_isolate_bootstrap.renderer_page_script_environment();
                self.renderer_document_isolate_reservation = Some(reservation);
                Ok(PageVmRendererDocumentIsolateBootstrap {
                    renderer_document_isolate_bootstrap,
                })
            }
            #[cfg(test)]
            (
                None,
                PageVmRendererDocumentIsolateMode::StandaloneWithoutOwnerReservationTest {
                    residence,
                },
            ) => {
                let v8_foreground_task_sender = page_runtime_task_source
                    .v8_foreground_task_sender()
                    .ok_or_else(|| {
                        anyhow::anyhow!(
                            "standalone PageVm test is missing its typed V8 foreground source"
                        )
                    })?;
                let renderer_document_isolate_bootstrap = residence.with_owner_runtime(|| {
                    RendererDocumentIsolateHandle::new_standalone_without_owner_reservation_for_test(
                        v8_foreground_task_sender,
                    )
                });
                Ok(PageVmRendererDocumentIsolateBootstrap {
                    renderer_document_isolate_bootstrap: renderer_document_isolate_bootstrap?,
                })
            }
            (None, PageVmRendererDocumentIsolateMode::RequireOwnerReservation) => {
                #[cfg(test)]
                {
                    Err(anyhow::anyhow!(
                        "PageVmRuntimeHooks::standalone_without_owner_reservation_for_test() is required for direct no-owner test PageVm construction"
                    ))
                }
                #[cfg(not(test))]
                {
                    Err(anyhow::anyhow!(
                        "production PageVm creation requires an owner-local renderer document isolate reservation"
                    ))
                }
            }
        }
    }
}
