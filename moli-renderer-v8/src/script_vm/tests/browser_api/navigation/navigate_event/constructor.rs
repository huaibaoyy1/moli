use super::*;

#[test]
fn same_document_navigation_fires_navigate_event_before_mutation() {
    let mut vm = new_storage_test_vm("https://example.com/base");

    let result = vm
        .eval(
            r##"
            (() => {
              const seen = {};
              let capturedDestination = null;
              navigation.onnavigate = e => {
                capturedDestination = e.destination;
                seen.type = e.type;
                seen.navigationType = e.navigationType;
                seen.cancelable = e.cancelable;
                seen.canIntercept = e.canIntercept;
                seen.hashChange = e.hashChange;
                seen.destinationHash = new URL(e.destination.url).hash;
                seen.destinationState = e.destination.getState().ok;
                seen.destinationStateCloned = e.destination.getState() !== e.destination.getState();
                seen.destinationOwnSlots = Object.getOwnPropertyNames(e.destination)
                  .filter(name => name.startsWith("__lmNavigationDestination"))
                  .sort();
                Object.defineProperties(e.destination, {
                  __lmNavigationDestinationState: { value: { ok: 99 }, configurable: true },
                  __lmNavigationDestinationEntry: { value: null, configurable: true }
                });
                seen.destinationStateAfterSpoof = e.destination.getState().ok;
                seen.syntheticIntercept = (() => {
                  try {
                    new NavigateEvent("navigate", {
                      destination: e.destination,
                      signal: new AbortController().signal
                    }).intercept();
                    return "no throw";
                  } catch (error) {
                    return `${error.name}:${error instanceof DOMException}:${error.code}`;
                  }
                })();
                e.preventDefault();
              };
              const startLength = history.length;
              history.pushState({ ok: 7 }, "", "#blocked");
              return JSON.stringify({
                seen,
                hash: location.hash,
                state: history.state,
                lengthUnchanged: history.length === startLength,
                noInitThrows: (() => {
                  try {
                    new NavigateEvent("navigate");
                    return false;
                  } catch (error) {
                    return error.name === "TypeError";
                  }
                })(),
                missingSignalThrows: (() => {
                  try {
                    new NavigateEvent("navigate", { destination: capturedDestination });
                    return false;
                  } catch (error) {
                    return error.name === "TypeError";
                  }
                })()
              });
            })()
            "##,
        )
        .expect("same-document navigate event probe should evaluate");

    assert_eq!(
        result,
        r##"{"seen":{"type":"navigate","navigationType":"push","cancelable":true,"canIntercept":true,"hashChange":false,"destinationHash":"#blocked","destinationState":7,"destinationStateCloned":true,"destinationOwnSlots":[],"destinationStateAfterSpoof":7,"syntheticIntercept":"SecurityError:true:18"},"hash":"","state":null,"lengthUnchanged":true,"noInitThrows":true,"missingSignalThrows":true}"##
    );
}

#[test]
fn canceled_post_form_navigation_aborts_signal_without_synthetic_timer() {
    let mut vm = new_storage_test_vm("https://example.com/form-page");

    let setup = vm
        .eval(
            r##"
            (() => {
              const root = document.body || document.documentElement || document.appendChild(document.createElement("html"));
              if (!document.body && root === document.documentElement) {
                root.appendChild(document.createElement("body"));
              }
              const host = document.body || root;
              const form = document.createElement("form");
              form.action = "/submitted";
              form.method = "post";
              const input = document.createElement("input");
              input.name = "q";
              input.value = "value";
              form.appendChild(input);
              host.appendChild(form);
              globalThis.__lmCanceledFormNavigationLog = [];
              navigation.onnavigate = event => {
                __lmCanceledFormNavigationLog.push([
                  "navigate",
                  event.navigationType,
                  event.cancelable,
                  event.signal.aborted,
                  location.href
                ].join(":"));
                event.signal.addEventListener("abort", () => {
                  __lmCanceledFormNavigationLog.push([
                    "abort",
                    event.signal.reason.name,
                    location.href
                  ].join(":"));
                });
                event.preventDefault();
              };
              navigation.onnavigateerror = event => {
                __lmCanceledFormNavigationLog.push([
                  "error",
                  event.error.name,
                  location.href
                ].join(":"));
              };
              form.requestSubmit();
              return __lmCanceledFormNavigationLog.join("|");
            })()
            "##,
        )
        .expect("canceled form navigation setup should evaluate");

    assert_eq!(
        setup,
        "navigate:replace:true:false:https://example.com/form-page|abort:AbortError:https://example.com/form-page|error:AbortError:https://example.com/form-page"
    );
    assert!(
        !vm.has_ready_timeout(),
        "canceling a POST form navigation on the current event loop must not create a timer task"
    );
}

#[test]
fn cross_document_unload_lifecycle_orders_pagehide_before_unload_without_timer() {
    let mut vm = new_storage_test_vm("https://example.com/base");

    let lifecycle = vm
        .eval(
            r##"
            (() => {
              const log = [];
              addEventListener("beforeunload", event => log.push(`beforeunload:${event.isTrusted}`));
              addEventListener("pagehide", event => log.push([
                "pagehide",
                event instanceof PageTransitionEvent,
                event.persisted,
                event.bubbles,
                event.cancelable,
                event.isTrusted
              ].join(":")));
              addEventListener("unload", event => log.push(`unload:${event.isTrusted}`));
              navigation.navigate("/next-document");
              return log.join("|");
            })()
            "##,
        )
        .expect("cross-document unload lifecycle should evaluate");

    assert_eq!(
        lifecycle,
        "beforeunload:true|pagehide:true:false:true:true:true|unload:true"
    );
    assert!(
        !vm.has_ready_timeout(),
        "pagehide is part of the unload step and must not create an independent timer task"
    );
}

#[test]
fn navigate_event_intercept_option_stringification_preserves_thrown_exception() {
    let mut vm = new_storage_test_vm("https://example.com/base");

    let result = vm
        .eval(
            r##"
            (() => {
              const seen = [];
              navigation.onnavigate = e => {
                for (const key of ["focusReset", "scroll"]) {
                  try {
                    e.intercept({
                      [key]: {
                        toString() {
                          throw new RangeError(`${key}:sentinel`);
                        }
                      }
                    });
                    seen.push(`${key}:no throw`);
                  } catch (error) {
                    seen.push(`${key}:${error.name}:${error.message}`);
                  }
                }
                e.preventDefault();
              };
              history.pushState(null, "", "#stringify-options");
              return seen.join("|");
            })()
            "##,
        )
        .expect("NavigateEvent intercept option probe should evaluate");

    assert_eq!(
        result,
        "focusReset:RangeError:focusReset:sentinel|scroll:RangeError:scroll:sentinel"
    );
}

#[test]
fn navigate_event_constructor_reflects_required_members_and_defaults() {
    let mut vm = new_storage_test_vm("https://example.com/base");

    let result = vm
        .eval(
            r##"
            (() => {
              const probeThrow = callback => {
                try {
                  callback();
                  return "no throw";
                } catch (error) {
                  return error.name;
                }
              };
              let destination = null;
              navigation.onnavigate = e => destination = e.destination;
              history.pushState({ statevar: "state" }, "", "#destination");
              const signal = new AbortController().signal;
              const info = { some: "object" };
              const formData = new FormData();
              const sourceElement = document.createElement("a");
              const methodNames = ["intercept", "deferPageSwap", "scroll"];
              const methodShape = (event, name) => {
                const descriptor = Object.getOwnPropertyDescriptor(NavigateEvent.prototype, name);
                const value = descriptor && descriptor.value;
                return [
                  name,
                  typeof value,
                  value && value.name,
                  value && value.length,
                  descriptor && descriptor.enumerable,
                  descriptor && descriptor.writable,
                  descriptor && descriptor.configurable,
                  Object.prototype.hasOwnProperty.call(event, name)
                ].join(":");
              };
              const full = new NavigateEvent("navigate", {
                navigationType: "replace",
                destination,
                canIntercept: true,
                userInitiated: true,
                hashChange: true,
                signal,
                formData,
                downloadRequest: "download",
                info,
                hasUAVisualTransition: true,
                sourceElement
              });
              const defaults = new NavigateEvent("navigate", { destination, signal });
              return JSON.stringify({
                noDictionary: probeThrow(() => new NavigateEvent("navigate")),
                noDestination: probeThrow(() => new NavigateEvent("navigate", {
                  signal,
                  canIntercept: false,
                  userInitiated: false,
                  hashChange: false
                })),
                noSignal: probeThrow(() => new NavigateEvent("navigate", { destination })),
                full: [
                  full.navigationType,
                  full.destination === destination,
                  full.canIntercept,
                  full.userInitiated,
                  full.hashChange,
                  full.signal === signal,
                  full.formData === formData,
                  full.downloadRequest,
                  full.info === info,
                  full.hasUAVisualTransition,
                  full.sourceElement === sourceElement
                ].join("|"),
                defaults: [
                  defaults.navigationType,
                  defaults.canIntercept,
                  defaults.userInitiated,
                  defaults.hashChange,
                  defaults.formData === null,
                  defaults.downloadRequest === null,
                  defaults.info === undefined,
                  defaults.sourceElement === null,
                  defaults.hasUAVisualTransition
                ].join("|"),
                methodKeys: Object.keys(full)
                  .filter(name => methodNames.includes(name))
                  .join(","),
                methods: methodNames.map(name => methodShape(full, name)).join("|")
              });
            })()
            "##,
        )
        .expect("NavigateEvent constructor probe should evaluate");

    assert_eq!(
        result,
        r#"{"noDictionary":"TypeError","noDestination":"TypeError","noSignal":"TypeError","full":"replace|true|true|true|true|true|true|download|true|true|true","defaults":"push|false|false|false|true|true|true|true|false","methodKeys":"","methods":"intercept:function:intercept:0:true:true:true:false|deferPageSwap:function:deferPageSwap:0:true:true:true:false|scroll:function:scroll:0:true:true:true:false"}"#
    );
}

#[test]
fn navigation_transition_constructor_surface_is_present_but_illegal() {
    let mut vm = new_storage_test_vm("https://example.com/base");

    let result = vm
        .eval(
            r#"
            (() => {
              const probeThrow = callback => {
                try {
                  callback();
                  return "no throw";
                } catch (error) {
                  return error.name;
                }
              };
              return JSON.stringify({
                type: typeof NavigationTransition,
                prototypeObject: typeof NavigationTransition.prototype,
                hasCommittedPrototypeMember: "committed" in NavigationTransition.prototype,
                initialTransition: navigation.transition,
                construct: probeThrow(() => new NavigationTransition())
              });
            })()
            "#,
        )
        .expect("NavigationTransition constructor surface should evaluate");

    assert_eq!(
        result,
        r#"{"type":"function","prototypeObject":"object","hasCommittedPrototypeMember":true,"initialTransition":null,"construct":"TypeError"}"#
    );
}

#[test]
fn intercepted_same_document_navigation_exposes_transition() {
    let mut vm = new_storage_test_vm("https://example.com/base");

    let result = vm
        .eval(
            r##"
            (() => {
              const from = navigation.currentEntry;
              globalThis.__lmInterceptTransitionLog = [];
              const record = name => globalThis.__lmInterceptTransitionLog.push({
                name,
                transitionObject: navigation.transition !== null,
                transitionBrand: navigation.transition instanceof NavigationTransition,
                fromMatches: navigation.transition?.from === from,
                navigationType: navigation.transition?.navigationType ?? null
              });
              navigation.addEventListener("navigate", () => record("navigate"));
              navigation.addEventListener("currententrychange", () => record("currententrychange"));
              navigation.addEventListener("navigatesuccess", () => record("navigatesuccess"));
              navigation.onnavigate = event => event.intercept({
                handler() { record("handler"); }
              });
              const result = navigation.navigate("#one");
              return JSON.stringify({
                log: globalThis.__lmInterceptTransitionLog,
                transitionAfterNavigate: navigation.transition !== null,
                committedPromise: typeof result.committed.then === "function",
                finishedPromise: typeof result.finished.then === "function"
              });
            })()
            "##,
        )
        .expect("intercepted transition probe should evaluate");

    assert_eq!(
        result,
        r##"{"log":[{"name":"navigate","transitionObject":false,"transitionBrand":false,"fromMatches":false,"navigationType":null},{"name":"currententrychange","transitionObject":true,"transitionBrand":true,"fromMatches":true,"navigationType":"push"},{"name":"handler","transitionObject":true,"transitionBrand":true,"fromMatches":true,"navigationType":"push"}],"transitionAfterNavigate":true,"committedPromise":true,"finishedPromise":true}"##
    );
    let after_microtask = vm
        .eval(
            r##"JSON.stringify({
              log: globalThis.__lmInterceptTransitionLog,
              transitionAfterNavigate: navigation.transition
            })"##,
        )
        .expect("intercepted transition microtask probe should evaluate");
    assert_eq!(
        after_microtask,
        r##"{"log":[{"name":"navigate","transitionObject":false,"transitionBrand":false,"fromMatches":false,"navigationType":null},{"name":"currententrychange","transitionObject":true,"transitionBrand":true,"fromMatches":true,"navigationType":"push"},{"name":"handler","transitionObject":true,"transitionBrand":true,"fromMatches":true,"navigationType":"push"},{"name":"navigatesuccess","transitionObject":true,"transitionBrand":true,"fromMatches":true,"navigationType":"push"}],"transitionAfterNavigate":null}"##
    );
}

#[test]
fn navigation_transition_object_keeps_declared_brand_and_members() {
    let mut vm = new_storage_test_vm("https://example.com/base");

    let result = vm
        .eval(
            r##"
            (() => {
              const from = navigation.currentEntry;
              let observed = "";
              navigation.onnavigate = event => event.intercept({
                handler() {
                  const transition = navigation.transition;
                  observed = [
                    transition instanceof NavigationTransition,
                    Object.prototype.toString.call(transition),
                    Object.keys(transition).join(","),
                    Object.getOwnPropertyNames(transition)
                      .filter(name => name.startsWith("__lmNavigationTransition"))
                      .join(","),
                    Object.hasOwn(transition, "from"),
                    Object.getOwnPropertyDescriptor(NavigationTransition.prototype, "from").enumerable,
                    Object.getOwnPropertyDescriptor(NavigationTransition.prototype, Symbol.toStringTag).writable,
                    transition.from === from,
                    transition.to !== null && typeof transition.to === "object",
                    transition.navigationType,
                    transition.committed instanceof Promise,
                    transition.finished instanceof Promise
                  ].join("|");
                }
              });
              navigation.navigate("#one");
              return observed;
            })()
            "##,
        )
        .expect("declared NavigationTransition probe should evaluate");

    assert_eq!(
        result,
        "true|[object NavigationTransition]|||false|true|false|true|true|push|true|true"
    );
}

