#[test]
fn transform_stream_readable_strategy_size_controls_enqueue_desired_size() {
    let mut vm = new_storage_test_vm("https://example.com/");

    let initial = vm
        .eval(
            r#"
            (() => {
                globalThis.__transformReadableStrategyEvents = [];
                const stream = new TransformStream({
                    transform(chunk, controller) {
                        globalThis.__transformReadableStrategyEvents.push(
                            `before:${chunk.label}:${controller.desiredSize}`
                        );
                        controller.enqueue(chunk);
                        globalThis.__transformReadableStrategyEvents.push(
                            `after:${chunk.label}:${controller.desiredSize}`
                        );
                    }
                }, undefined, {
                    highWaterMark: 5,
                    size(chunk) {
                        globalThis.__transformReadableStrategyEvents.push(`size:${chunk.label}:${chunk.units}`);
                        return chunk.units;
                    }
                });
                globalThis.__transformReadableStrategyStream = stream;
                const writer = stream.writable.getWriter();
                writer.write({ label: "a", units: 2 });
                writer.write({ label: "b", units: 4 });
                return JSON.stringify(globalThis.__transformReadableStrategyEvents);
            })()
            "#,
        )
        .expect("TransformStream readable strategy size setup should evaluate");
    assert_eq!(initial, "[]");

    let after_reads = vm
        .eval(
            r#"
            (() => {
                const reader = globalThis.__transformReadableStrategyStream.readable.getReader();
                reader.read().then(({ value, done }) => {
                    globalThis.__transformReadableStrategyEvents.push(`read:${value.label}:${done}`);
                });
                reader.read().then(({ value, done }) => {
                    globalThis.__transformReadableStrategyEvents.push(`read:${value.label}:${done}`);
                });
                return JSON.stringify(globalThis.__transformReadableStrategyEvents);
            })()
            "#,
        )
        .expect("TransformStream readable strategy queued reads should evaluate");
    assert_eq!(
        after_reads,
        r#"["before:a:5","size:a:2","after:a:3","before:b:3","size:b:4","after:b:-1"]"#
    );

    let settled = vm
        .eval("JSON.stringify(globalThis.__transformReadableStrategyEvents)")
        .expect("TransformStream readable strategy queued reads should settle");
    assert_eq!(
        settled,
        r#"["before:a:5","size:a:2","after:a:3","before:b:3","size:b:4","after:b:-1","read:a:false","read:b:false"]"#
    );
}

#[test]
fn transform_stream_readable_high_water_mark_gates_pending_writes() {
    let mut vm = new_storage_test_vm("https://example.com/");

    let initial = vm
        .eval(
            r#"
            (() => {
                globalThis.__transformReadableHwmEvents = [];
                globalThis.__transformReadableHwmStream = new TransformStream({
                    transform(chunk, controller) {
                        globalThis.__transformReadableHwmEvents.push(`transform:${chunk}`);
                        controller.enqueue(chunk);
                    }
                }, undefined, { highWaterMark: 2 });
                const writer = globalThis.__transformReadableHwmStream.writable.getWriter();
                writer.write(0);
                writer.write(1);
                writer.write(2).then(() => {
                    globalThis.__transformReadableHwmEvents.push("write-2:resolved");
                });
                return JSON.stringify(globalThis.__transformReadableHwmEvents);
            })()
            "#,
        )
        .expect("TransformStream readable HWM setup should evaluate");
    assert_eq!(initial, "[]");

    let after_read = vm
        .eval(
            r#"
            (() => {
                const reader = globalThis.__transformReadableHwmStream.readable.getReader();
                reader.read().then(({ value, done }) => {
                    globalThis.__transformReadableHwmEvents.push(`read:${value}:${done}`);
                });
                return JSON.stringify(
                    globalThis.__transformReadableHwmEvents.filter(event => event.startsWith("transform:"))
                );
            })()
            "#,
        )
        .expect("TransformStream readable HWM read should evaluate");
    assert_eq!(after_read, r#"["transform:0","transform:1"]"#);

    let settled = vm
        .eval(
            r#"
            JSON.stringify(
                globalThis.__transformReadableHwmEvents
                    .filter(event => event.startsWith("read:") || event.startsWith("write-"))
                    .sort()
            )
            "#,
        )
        .expect("TransformStream readable HWM promises should settle");
    assert_eq!(settled, r#"["read:0:false","write-2:resolved"]"#);
}

#[test]
fn transform_stream_default_readable_high_water_mark_waits_for_read_demand() {
    let mut vm = new_storage_test_vm("https://example.com/");

    let initial = vm
        .eval(
            r#"
            (() => {
                globalThis.__transformDefaultReadableHwmEvents = [];
                globalThis.__transformDefaultReadableHwmStream = new TransformStream({
                    transform(chunk, controller) {
                        globalThis.__transformDefaultReadableHwmEvents.push(
                            `before:${controller.desiredSize}`
                        );
                        controller.enqueue(chunk);
                        globalThis.__transformDefaultReadableHwmEvents.push(
                            `after-first:${controller.desiredSize}`
                        );
                        controller.enqueue(`${chunk}-extra`);
                        globalThis.__transformDefaultReadableHwmEvents.push(
                            `after-second:${controller.desiredSize}`
                        );
                    }
                });
                const writer = globalThis.__transformDefaultReadableHwmStream.writable.getWriter();
                writer.write("x").then(() => {
                    globalThis.__transformDefaultReadableHwmEvents.push("write:resolved");
                });
                return JSON.stringify(globalThis.__transformDefaultReadableHwmEvents);
            })()
            "#,
        )
        .expect("TransformStream default readable HWM setup should evaluate");
    assert_eq!(initial, "[]");

    let after_read = vm
        .eval(
            r#"
            (() => {
                const reader = globalThis.__transformDefaultReadableHwmStream.readable.getReader();
                reader.read().then(({ value, done }) => {
                    globalThis.__transformDefaultReadableHwmEvents.push(`read:${value}:${done}`);
                });
                return JSON.stringify(
                    globalThis.__transformDefaultReadableHwmEvents.filter(event => event !== "write:resolved")
                );
            })()
            "#,
        )
        .expect("TransformStream default readable HWM read should evaluate");
    assert_eq!(after_read, "[]");

    let transformed = vm
        .eval(
            r#"
            JSON.stringify(
                globalThis.__transformDefaultReadableHwmEvents
                    .filter(event => event !== "write:resolved" && !event.startsWith("read:"))
            )
            "#,
        )
        .expect("TransformStream default readable HWM transform should run after read demand");
    assert_eq!(
        transformed,
        r#"["before:0","after-first:0","after-second:-1"]"#
    );

    let settled = vm
        .eval(
            r#"
            JSON.stringify(
                globalThis.__transformDefaultReadableHwmEvents
                    .filter(event => event.startsWith("read:") || event.startsWith("write:"))
                    .sort()
            )
            "#,
        )
        .expect("TransformStream default readable HWM promises should settle");
    assert_eq!(settled, r#"["read:x:false","write:resolved"]"#);
}

#[test]
fn transform_stream_writable_strategy_size_runs_before_transform() {
    let mut vm = new_storage_test_vm("https://example.com/");

    let result = vm
        .eval(
            r#"
            (() => {
                const events = [];
                const stream = new TransformStream({
                    transform(chunk, controller) {
                        events.push(`transform:${chunk.label}:${controller.desiredSize}`);
                        controller.enqueue(chunk);
                    }
                }, {
                    highWaterMark: 7,
                    size(chunk) {
                        events.push(`writable-size:${chunk.label}:${chunk.writeUnits}`);
                        return chunk.writeUnits;
                    }
                }, {
                    highWaterMark: 5,
                    size(chunk) {
                        events.push(`readable-size:${chunk.label}:${chunk.readUnits}`);
                        return chunk.readUnits;
                    }
                });
                const writer = stream.writable.getWriter();
                globalThis.__transformWritableStrategyEvents = events;
                const before = writer.desiredSize;
                writer.write({ label: "a", writeUnits: 2, readUnits: 3 });
                const after = writer.desiredSize;
                return JSON.stringify({ before, after, events });
            })()
            "#,
        )
        .expect("TransformStream writable strategy size should evaluate");

    assert_eq!(
        result,
        r#"{"before":7,"after":5,"events":["writable-size:a:2"]}"#
    );

    let settled = vm
        .eval("JSON.stringify(globalThis.__transformWritableStrategyEvents)")
        .expect("TransformStream strategy algorithms should settle");
    assert_eq!(
        settled,
        r#"["writable-size:a:2","transform:a:5","readable-size:a:3"]"#
    );
}

#[test]
fn transform_stream_bad_readable_strategy_size_rejects_identity_write() {
    let mut vm = new_storage_test_vm("https://example.com/");

    let initial = vm
        .eval(
            r#"
            (() => {
                globalThis.__transformBadReadableSizeEvents = [];
                const stream = new TransformStream(undefined, undefined, {
                    highWaterMark: 1,
                    size() {
                        return NaN;
                    }
                });
                const writer = stream.writable.getWriter();
                writer.write("x").then(
                    () => globalThis.__transformBadReadableSizeEvents.push("write:resolved"),
                    error => globalThis.__transformBadReadableSizeEvents.push(`write:${error.name}`)
                );
                return JSON.stringify(globalThis.__transformBadReadableSizeEvents);
            })()
            "#,
        )
        .expect("TransformStream bad readable size identity setup should evaluate");
    assert_eq!(initial, "[]");

    let settled = vm
        .eval("JSON.stringify(globalThis.__transformBadReadableSizeEvents)")
        .expect("TransformStream bad readable size identity write should settle");
    assert_eq!(settled, r#"["write:RangeError"]"#);
}

#[test]
fn transform_stream_caught_enqueue_strategy_error_errors_stream_but_resolves_write() {
    let mut vm = new_storage_test_vm("https://example.com/");

    let initial = vm
        .eval(
            r#"
            (() => {
                globalThis.__transformCaughtEnqueueEvents = [];
                const stream = new TransformStream({
                    transform(chunk, controller) {
                        try {
                            controller.enqueue(chunk);
                        } catch (error) {
                            globalThis.__transformCaughtEnqueueEvents.push(`enqueue:${error.name}`);
                        }
                    }
                }, undefined, {
                    highWaterMark: 1,
                    size() {
                        return -1;
                    }
                });
                const writer = stream.writable.getWriter();
                writer.write("x").then(
                    () => {
                        globalThis.__transformCaughtEnqueueEvents.push("write:resolved");
                        writer.ready.catch(error => {
                            globalThis.__transformCaughtEnqueueEvents.push(`ready:${error.name}`);
                        });
                        writer.closed.catch(error => {
                            globalThis.__transformCaughtEnqueueEvents.push(`closed:${error.name}`);
                        });
                        stream.readable.getReader().closed.catch(error => {
                            globalThis.__transformCaughtEnqueueEvents.push(`readable:${error.name}`);
                        });
                    },
                    error => globalThis.__transformCaughtEnqueueEvents.push(`write:${error.name}`)
                );
                return JSON.stringify(globalThis.__transformCaughtEnqueueEvents);
            })()
            "#,
        )
        .expect("TransformStream caught enqueue strategy error setup should evaluate");
    assert_eq!(initial, "[]");

    let settled = vm
        .eval("JSON.stringify(globalThis.__transformCaughtEnqueueEvents.sort())")
        .expect("TransformStream caught enqueue strategy error promises should settle");
    assert_eq!(
        settled,
        r#"["closed:RangeError","enqueue:RangeError","readable:RangeError","ready:RangeError","write:resolved"]"#
    );
}
