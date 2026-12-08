use super::*;

pub(super) const MUTATION_OBSERVER_ID_SLOT: &str = "__lmMutationObserverId";
pub(super) const INTERSECTION_OBSERVER_ID_SLOT: &str = "__lmIntersectionObserverId";
pub(super) const INTERSECTION_OBSERVER_ROOT_SLOT: &str = "__lmIntersectionObserverRoot";
pub(super) const INTERSECTION_OBSERVER_ROOT_MARGIN_SLOT: &str = "__lmIntersectionObserverRootMargin";
pub(super) const INTERSECTION_OBSERVER_SCROLL_MARGIN_SLOT: &str = "__lmIntersectionObserverScrollMargin";
pub(super) const INTERSECTION_OBSERVER_THRESHOLDS_SLOT: &str = "__lmIntersectionObserverThresholds";
pub(super) const INTERSECTION_OBSERVER_DELAY_SLOT: &str = "__lmIntersectionObserverDelay";
pub(super) const INTERSECTION_OBSERVER_TRACK_VISIBILITY_SLOT: &str = "__lmIntersectionObserverTrackVisibility";
pub(super) const ROOTLESS_IO_CONTENT_FLOW_STEP_PX: f64 = 80.0;
pub(super) const ROOTLESS_IO_FLOW_COUNT_LIMIT: usize = 4096;
pub(super) const ROOTLESS_IO_SUBTREE_SCAN_LIMIT: usize = 256;
pub(super) const ROOTLESS_IO_VERTICAL_GEOMETRY_PROPERTIES: [&str; 18] = [
    "position",
    "top",
    "bottom",
    "inset",
    "inset-block",
    "inset-block-start",
    "inset-block-end",
    "margin",
    "margin-top",
    "margin-bottom",
    "margin-block",
    "margin-block-start",
    "margin-block-end",
    "height",
    "min-height",
    "max-height",
    "transform",
    "translate",
];

#[derive(Default)]
pub(crate) struct ObserverStore {
    pub(super) callback_registry: callback::ObserverCallbackRegistry,
    pub(super) next_mutation_observer_id: u32,
    pub(super) mutation_observers: HashMap<u32, MutationObserverState>,
    pub(super) mutation_delivery_scheduled: bool,
    pub(super) next_intersection_observer_id: u32,
    pub(super) intersection_observers: HashMap<u32, IntersectionObserverState>,
    pub(super) intersection_check_scheduled: bool,
    pub(super) intersection_delivery_scheduled: bool,
    // Geometry facts are derived from the current DOM and shared by every
    // observation in one mutation generation. `queue_mutation_records` owns
    // invalidation, matching the observer controller's update lifecycle.
    pub(super) rootless_geometry_cache: RootlessIntersectionGeometryCache,
}


pub(super) struct MutationObserverState {
    pub(super) observer: v8::Global<v8::Object>,
    pub(super) callback: callback::ObserverCallback,
    pub(super) registrations: Vec<MutationObserverRegistration>,
    pub(super) queued_records: Vec<QueuedMutationRecord>,
}

#[derive(Clone)]
pub(super) struct MutationObserverRegistration {
    pub(super) target: NativeNodeId,
    pub(super) options: MutationObserverOptions,
}

#[derive(Clone, Default)]
pub(super) struct MutationObserverOptions {
    pub(super) child_list: bool,
    pub(super) attributes: bool,
    pub(super) character_data: bool,
    pub(super) subtree: bool,
    pub(super) attribute_old_value: bool,
    pub(super) character_data_old_value: bool,
    pub(super) attribute_filter: Option<HashSet<String>>,
}

#[derive(Clone)]
pub(super) struct QueuedMutationRecord {
    pub(super) target: NativeNodeId,
    pub(super) kind: QueuedMutationRecordKind,
}

#[derive(Clone, Copy)]
pub(super) struct ObserverMutationPlan {
    pub(super) queue_mutation_delivery: bool,
    pub(super) intersection: IntersectionMutationPlan,
}

#[derive(Clone, Copy)]
pub(super) enum IntersectionMutationPlan {
    None,
    CheckNow,
    ScheduleCheck,
}

#[derive(Clone)]
pub(super) enum QueuedMutationRecordKind {
    Attributes {
        attribute_name: String,
        attribute_namespace: Option<String>,
        old_value: Option<String>,
    },
    CharacterData {
        old_value: Option<String>,
    },
    ChildList {
        added_nodes: Arc<[NativeNodeId]>,
        removed_nodes: Arc<[NativeNodeId]>,
        previous_sibling: Option<NativeNodeId>,
        next_sibling: Option<NativeNodeId>,
    },
}

pub(super) struct IntersectionObserverState {
    pub(super) observer: v8::Global<v8::Object>,
    pub(super) callback: callback::ObserverCallback,
    // Preserve observation order; duplicate observe() leaves the position unchanged.
    pub(super) observed_targets: IndexSet<NativeNodeId>,
    pub(super) queued_entries: Vec<QueuedIntersectionEntry>,
    pub(super) last_reported_entries: HashMap<NativeNodeId, LastReportedIntersection>,
    pub(super) options: IntersectionObserverOptions,
}

#[derive(Clone)]
pub(super) struct IntersectionObserverOptions {
    pub(super) root: Option<NativeNodeId>,
    pub(super) root_margin: String,
    pub(super) scroll_margin: String,
    pub(super) thresholds: Vec<f64>,
    pub(super) delay: i32,
    pub(super) track_visibility: bool,
}

#[derive(Clone, Copy)]
pub(super) struct QueuedIntersectionEntry {
    pub(super) target: NativeNodeId,
    pub(super) metrics: IntersectionEntryMetrics,
    pub(super) time: f64,
}

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "IntersectionObserver")]
pub(super) struct IntersectionObserverConstructorArgs<'s> {
    #[webidl(
        required,
        converter = "callback_function",
        missing_message = "Failed to construct 'IntersectionObserver': parameter 1 is not a function."
    )]
    pub(super) callback: webidl::WebIdlCallbackFunction,
    #[webidl(index = 1, converter = "raw")]
    pub(super) options: Option<v8::Local<'s, v8::Value>>,
}

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "MutationObserver")]
pub(super) struct MutationObserverConstructorArgs {
    #[webidl(
        required,
        converter = "callback_function",
        missing_message = "Failed to construct 'MutationObserver': parameter 1 is not a function."
    )]
    pub(super) callback: webidl::WebIdlCallbackFunction,
}

#[derive(webidl::WebIdlDictionary)]
#[webidl(prefix = "IntersectionObserverInit")]
pub(super) struct IntersectionObserverInitMembers<'s> {
    #[webidl(with = intersection_observer_root_member)]
    pub(super) root: Option<NativeNodeId>,
    #[webidl(default = "0px")]
    pub(super) root_margin: String,
    #[webidl(default = "0px")]
    pub(super) scroll_margin: String,
    #[webidl(legacy_nullish, converter = "raw")]
    pub(super) threshold: Option<v8::Local<'s, v8::Value>>,
    #[webidl(default = 0)]
    pub(super) delay: i32,
    #[webidl(default = false)]
    pub(super) track_visibility: bool,
}

impl Default for IntersectionObserverOptions {
    fn default() -> Self {
        Self {
            root: None,
            root_margin: "0px 0px 0px 0px".to_owned(),
            scroll_margin: "0px 0px 0px 0px".to_owned(),
            thresholds: vec![0.0],
            delay: 0,
            track_visibility: false,
        }
    }
}


impl ObserverStore {
    pub(super) fn init_mutation_observer(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        observer: v8::Local<'_, v8::Object>,
        callback: callback::ObserverCallback,
    ) {
        let id = self.alloc_mutation_observer_id();
        self.mutation_observers.insert(
            id,
            MutationObserverState {
                observer: v8::Global::new(scope, observer),
                callback,
                registrations: Vec::new(),
                queued_records: Vec::new(),
            },
        );
        set_private_value(
            scope,
            observer,
            MUTATION_OBSERVER_ID_SLOT,
            v8::Number::new(scope, id as f64).into(),
        );
    }

    pub(super) fn observe_mutation_target(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        observer: v8::Local<'_, v8::Object>,
        target: NativeNodeId,
        options: MutationObserverOptions,
    ) -> bool {
        let Some(id) = mutation_observer_id_from_object(scope, observer) else {
            return false;
        };
        let Some(state) = self.mutation_observers.get_mut(&id) else {
            return false;
        };
        if let Some(existing) = state
            .registrations
            .iter_mut()
            .find(|registration| registration.target == target)
        {
            existing.options = options;
        } else {
            state
                .registrations
                .push(MutationObserverRegistration { target, options });
        }
        true
    }

    pub(crate) fn has_active_mutation_observation(&self) -> bool {
        self.mutation_observers
            .values()
            .any(|state| !state.registrations.is_empty())
    }

    pub(crate) fn has_scheduled_mutation_delivery(&self) -> bool {
        self.mutation_delivery_scheduled
    }

    pub(super) fn disconnect_mutation_observer(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        observer: v8::Local<'_, v8::Object>,
    ) {
        let Some(id) = mutation_observer_id_from_object(scope, observer) else {
            return;
        };
        let Some(state) = self.mutation_observers.get_mut(&id) else {
            return;
        };
        state.registrations.clear();
        state.queued_records.clear();
    }

    pub(super) fn take_mutation_records(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        observer: v8::Local<'_, v8::Object>,
    ) -> Option<Vec<QueuedMutationRecord>> {
        let id = mutation_observer_id_from_object(scope, observer)?;
        Some(
            self.mutation_observers
                .get_mut(&id)
                .map(|state| mem::take(&mut state.queued_records))
                .unwrap_or_default(),
        )
    }

    pub(super) fn queue_mutation_records(
        &mut self,
        dom_host: &DomHost,
        effects: &DomMutationEffects,
    ) -> ObserverMutationPlan {
        if effects.did_change() {
            self.rootless_geometry_cache.clear();
        }
        let records = effects.observer_records().records();
        let mut queued_any = false;
        for record in records {
            for state in self.mutation_observers.values_mut() {
                if let Some(queued) = state.matching_record(dom_host, record) {
                    state.queued_records.push(queued);
                    queued_any = true;
                }
            }
        }
        // IntersectionObserver delivery used to piggyback on `!records.is_empty()`
        // as a "DOM was mutated" signal, because the pre-mutation_records_enabled
        // pipeline always pushed a record for every mutation. Now that records
        // are suppressed when no MutationObserver is registered, that proxy is
        // wrong: an IO-only page would never see threshold deliveries.
        //
        // Most mutations only need one browser-style async intersection update
        // before the JS turn ends. Keep synchronous checks for mutations that
        // connect/disconnect an observed target subtree so remove/reinsert pairs
        // still report exit/reentry transitions within the same turn, but avoid
        // re-reading every observed target for each unrelated attribute/text
        // mutation.
        let intersection = if !self.intersection_observers.is_empty() {
            if self.intersection_mutation_needs_sync(dom_host, effects) {
                IntersectionMutationPlan::CheckNow
            } else {
                IntersectionMutationPlan::ScheduleCheck
            }
        } else {
            IntersectionMutationPlan::None
        };
        ObserverMutationPlan {
            queue_mutation_delivery: queued_any,
            intersection,
        }
    }

    fn intersection_mutation_needs_sync(
        &self,
        dom_host: &DomHost,
        effects: &DomMutationEffects,
    ) -> bool {
        if self.intersection_observers.is_empty() {
            return false;
        }
        effects
            .tree()
            .disconnected_roots()
            .iter()
            .any(|removed_root| {
                self.intersection_observers.values().any(|state| {
                    state
                        .observed_targets
                        .iter()
                        .any(|target| is_ancestor_or_self(dom_host, *removed_root, *target))
                })
            })
            || effects
                .tree()
                .connected_roots()
                .iter()
                .any(|connected_root| {
                    self.intersection_observers.values().any(|state| {
                        state
                            .observed_targets
                            .iter()
                            .any(|target| is_ancestor_or_self(dom_host, *connected_root, *target))
                    })
                })
    }

    pub(super) fn coalesce_child_list_replacement_records(
        &mut self,
        target: NativeNodeId,
        added_nodes: &[NativeNodeId],
        removed_nodes: &[NativeNodeId],
        previous_sibling: Option<NativeNodeId>,
        next_sibling: Option<NativeNodeId>,
    ) {
        for state in self.mutation_observers.values_mut() {
            state.coalesce_child_list_replacement_records(
                target,
                added_nodes,
                removed_nodes,
                previous_sibling,
                next_sibling,
            );
        }
    }

    pub(super) fn init_intersection_observer(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        observer: v8::Local<'_, v8::Object>,
        callback: callback::ObserverCallback,
        options: IntersectionObserverOptions,
    ) {
        let id = self.alloc_intersection_observer_id();
        self.intersection_observers.insert(
            id,
            IntersectionObserverState {
                observer: v8::Global::new(scope, observer),
                callback,
                observed_targets: IndexSet::new(),
                queued_entries: Vec::new(),
                last_reported_entries: HashMap::new(),
                options,
            },
        );
        set_private_value(
            scope,
            observer,
            INTERSECTION_OBSERVER_ID_SLOT,
            v8::Number::new(scope, id as f64).into(),
        );
    }

    pub(super) fn intersection_observe_target(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        observer: v8::Local<'_, v8::Object>,
        target: NativeNodeId,
    ) -> Option<IntersectionObserverOptions> {
        let id = intersection_observer_id_from_object(scope, observer)?;
        let state = self.intersection_observers.get_mut(&id)?;
        if !state.observed_targets.insert(target) {
            return None;
        }
        Some(state.options.clone())
    }

    pub(super) fn intersection_unobserve_target(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        observer: v8::Local<'_, v8::Object>,
        target: NativeNodeId,
    ) {
        let Some(id) = intersection_observer_id_from_object(scope, observer) else {
            return;
        };
        let Some(state) = self.intersection_observers.get_mut(&id) else {
            return;
        };
        state.observed_targets.shift_remove(&target);
        state
            .queued_entries
            .retain(|queued| queued.target != target);
        state.last_reported_entries.remove(&target);
    }

    pub(super) fn disconnect_intersection_observer(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        observer: v8::Local<'_, v8::Object>,
    ) {
        let Some(id) = intersection_observer_id_from_object(scope, observer) else {
            return;
        };
        let Some(state) = self.intersection_observers.get_mut(&id) else {
            return;
        };
        state.observed_targets.clear();
        state.queued_entries.clear();
        state.last_reported_entries.clear();
    }

    pub(super) fn take_intersection_records(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        observer: v8::Local<'_, v8::Object>,
    ) -> Option<(Vec<QueuedIntersectionEntry>, IntersectionObserverOptions)> {
        let id = intersection_observer_id_from_object(scope, observer)?;
        self.intersection_observers
            .get_mut(&id)
            .map(|state| (mem::take(&mut state.queued_entries), state.options.clone()))
    }

    fn alloc_mutation_observer_id(&mut self) -> u32 {
        self.next_mutation_observer_id = self
            .next_mutation_observer_id
            .checked_add(1)
            .expect("MutationObserver id space exhausted");
        self.next_mutation_observer_id
    }

    fn alloc_intersection_observer_id(&mut self) -> u32 {
        self.next_intersection_observer_id = self
            .next_intersection_observer_id
            .checked_add(1)
            .expect("IntersectionObserver id space exhausted");
        self.next_intersection_observer_id
    }

    pub(super) fn collect_mutation_deliveries<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
    ) -> Vec<MutationObserverDelivery<'s>> {
        let mut deliveries = Vec::new();
        let mut ids: Vec<_> = self.mutation_observers.keys().copied().collect();
        ids.sort_unstable();
        for id in ids {
            let Some(state) = self.mutation_observers.get_mut(&id) else {
                continue;
            };
            if state.queued_records.is_empty() {
                continue;
            }
            let records = mem::take(&mut state.queued_records);
            let observer = v8::Local::new(scope, &state.observer);
            deliveries.push(MutationObserverDelivery {
                observer,
                callback: state.callback.prepare(scope),
                records,
            });
        }
        deliveries
    }

    pub(super) fn collect_intersection_deliveries<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
    ) -> Vec<IntersectionObserverDelivery<'s>> {
        let mut deliveries = Vec::new();
        for state in self.intersection_observers.values_mut() {
            if state.queued_entries.is_empty() {
                continue;
            }
            let entries = mem::take(&mut state.queued_entries);
            let observer = v8::Local::new(scope, &state.observer);
            deliveries.push(IntersectionObserverDelivery {
                observer,
                callback: state.callback.prepare(scope),
                entries,
                options: state.options.clone(),
            });
        }
        deliveries
    }

    pub(super) fn retire_execution_context_owner(
        &mut self,
        owner: crate::native_bridge::WindowExecutionContextOwner,
    ) -> usize {
        self.callback_registry
            .retire_execution_context_owner(owner)
            .saturating_add(self.retain_callbacks(|callback| !callback.is_owned_by(owner)))
    }

    pub(super) fn retire_context_token(
        &mut self,
        context_token: crate::native_bridge::RuntimeObservableContextToken,
    ) -> usize {
        self.callback_registry
            .retire_context_token(context_token)
            .saturating_add(
                self.retain_callbacks(|callback| !callback.belongs_to_context_token(context_token)),
            )
    }

    fn retain_callbacks(
        &mut self,
        mut retain: impl FnMut(&callback::ObserverCallback) -> bool,
    ) -> usize {
        let previous_count = self.mutation_observers.len() + self.intersection_observers.len();
        self.mutation_observers
            .retain(|_, state| retain(&state.callback));
        self.intersection_observers
            .retain(|_, state| retain(&state.callback));
        previous_count
            .saturating_sub(self.mutation_observers.len() + self.intersection_observers.len())
    }
}


pub(super) fn mutation_observer_id_from_object(
    scope: &mut v8::PinScope<'_, '_>,
    object: v8::Local<'_, v8::Object>,
) -> Option<u32> {
    observer_id_from_private_slot(scope, object, MUTATION_OBSERVER_ID_SLOT)
}

pub(super) fn intersection_observer_id_from_object(
    scope: &mut v8::PinScope<'_, '_>,
    object: v8::Local<'_, v8::Object>,
) -> Option<u32> {
    observer_id_from_private_slot(scope, object, INTERSECTION_OBSERVER_ID_SLOT)
}

fn observer_id_from_private_slot(
    scope: &mut v8::PinScope<'_, '_>,
    object: v8::Local<'_, v8::Object>,
    key: &str,
) -> Option<u32> {
    let object = v8::Local::new(scope, object);
    get_private_value(scope, object, key)
        .and_then(|value| value.number_value(scope))
        .filter(|value| value.is_finite() && *value >= 1.0)
        .map(|value| value as u32)
}

