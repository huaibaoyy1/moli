use super::*;

/// 推进计时任务，让排队的协商、收集与接通步骤执行完；不等待 15 秒的不可达判定。
async fn settle(vm: &mut ScriptVm) {
    let loader = ResourceRequestClient::new(&moli_fetch::FetchConfig::default()).expect("loader");
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(400);
    vm.advance_timers_until_deadline_for_test_with_deadline(&loader, deadline)
        .await
        .expect("RTC tasks should drain");
}

/// 执行一段 async 脚本并返回 `L` 中逐行记录的内容。
async fn rtc_lines(script: &str) -> Vec<String> {
    let mut vm = new_storage_test_vm("https://webrtc-loopback.test/");
    let script = format!(
        r#"globalThis.L = [];
        const T = async (name, run) => {{ try {{ L.push(name + ' ' + await run()); }} catch (error) {{ L.push(name + ' ' + error.name + ': ' + error.message); }} }};
        const wire = (a, b) => {{ a.onicecandidate = event => b.addIceCandidate(event.candidate); b.onicecandidate = event => a.addIceCandidate(event.candidate); }};
        const connect = async (a, b) => {{ await a.setLocalDescription(); await b.setRemoteDescription(a.localDescription); await b.setLocalDescription(); await a.setRemoteDescription(b.localDescription); }};
        (async () => {{ {script} }})().catch(error => L.push('ERR ' + error.stack));"#
    );
    vm.exec(&script, None).expect("RTC script should start");
    settle(&mut vm).await;
    let text = vm.eval("L.join('\\n')").expect("RTC log should be readable");
    text.lines().map(str::to_owned).collect()
}

/// 事件顺序与 `doc/evidence/s396/chrome156-rtc-1-loopback.txt`、`-7-transports.txt` 相同。
#[tokio::test]
async fn webrtc_loopback_connects_and_delivers_messages_in_chrome_order() {
    let lines = rtc_lines(
        r#"const a = new RTCPeerConnection, b = new RTCPeerConnection; wire(a, b);
        for (const [name, peer] of [['a', a], ['b', b]]) {
          peer.oniceconnectionstatechange = event => L.push(name + ' ice ' + peer.iceConnectionState + ' ' + event.isTrusted);
          peer.onconnectionstatechange = () => L.push(name + ' conn ' + peer.connectionState);
        }
        const channel = a.createDataChannel('x', { ordered: false, maxRetransmits: 3, protocol: 'p' });
        channel.onopen = () => { L.push('a open ' + channel.id); channel.send('hi'); channel.send(new Uint8Array([1, 2, 3])); L.push('buffered ' + channel.bufferedAmount); };
        channel.onbufferedamountlow = () => L.push('a low ' + channel.bufferedAmount);
        channel.onmessage = event => L.push('a got ' + event.data);
        b.ondatachannel = event => {
          const remote = event.channel;
          L.push('b datachannel ' + [event.isTrusted, remote.label, remote.id, remote.ordered, remote.maxRetransmits, remote.protocol, remote.negotiated, remote.readyState]);
          remote.onopen = () => { L.push('b open'); remote.send('yo'); };
          remote.onmessage = event => L.push('b got ' + (event.data.byteLength ?? event.data) + ' [' + event.origin + ']');
        };
        await connect(a, b);"#,
    )
    .await;
    let expected = [
        "b ice checking true", "b conn connecting", "a ice checking true", "a conn connecting",
        "b ice connected true", "a ice connected true", "b conn connected",
        "a open 1", "buffered 5", "b datachannel true,x,1,false,3,p,false,open", "b open",
        "a low 0", "b got hi []", "b got 3 []",
    ];
    assert_eq!(&lines[..expected.len()], expected, "{lines:?}");
    assert!(lines.contains(&"a conn connected".to_owned()) && lines.contains(&"a got yo".to_owned()), "{lines:?}");
}

/// 关闭时的事件与终态取自 `chrome156-rtc-15-close.txt`、`-14-parameters.txt`。
#[tokio::test]
async fn webrtc_close_notifies_channels_and_transports_like_chrome() {
    let lines = rtc_lines(
        r#"const a = new RTCPeerConnection, b = new RTCPeerConnection; wire(a, b);
        const channel = a.createDataChannel('n', { negotiated: true, id: 5 }), other = b.createDataChannel('n', { negotiated: true, id: 5 });
        await T('dup', () => a.createDataChannel('n', { negotiated: true, id: 5 }));
        await connect(a, b); if (channel.readyState !== 'open') await new Promise(done => channel.onopen = done);
        await new Promise(done => setTimeout(done, 30));
        const sctp = a.sctp, dtls = sctp.transport, ice = dtls.iceTransport;
        L.push([sctp.state, sctp.maxMessageSize, sctp.maxChannels, dtls.state, ice.state, ice.gatheringState, ice.role, dtls.getRemoteCertificates().length, ice.getLocalCandidates().length, ice.getSelectedCandidatePair().remote.sdpMid === ''].join());
        sctp.onstatechange = () => L.push('sctp ' + sctp.state); dtls.onstatechange = () => L.push('dtls ' + dtls.state);
        channel.onclosing = () => L.push('closing'); channel.onclose = () => L.push('close ' + channel.readyState);
        channel.onerror = event => L.push('error ' + [event.constructor.name, event.error.constructor.name, event.error.name, event.error.message, event.error.errorDetail, event.error.sctpCauseCode, channel.readyState]);
        other.onclosing = () => L.push('own closing'); other.onclose = () => L.push('own close');
        b.close(); L.push('sync ' + [channel.readyState, other.readyState, b.sctp.state, b.connectionState, b.iceGatheringState]);
        await new Promise(done => setTimeout(done, 30));
        L.push('after ' + [sctp.state, dtls.state, ice.state, a.connectionState, dtls.getRemoteCertificates().length]);
        await T('send', () => channel.send('a'));"#,
    )
    .await;
    assert_eq!(lines, [
        "dup OperationError: Failed to execute 'createDataChannel' on 'RTCPeerConnection': RTCDataChannel creation failed",
        "connected,262144,65535,connected,connected,complete,,1,1,true",
        "sync open,open,closed,closed,complete",
        "own closing", "own close", "closing",
        "error RTCErrorEvent,RTCError,OperationError,User-Initiated Abort, reason=Close called,sctp-failure,12,closed",
        "close closed", "sctp closed", "dtls closed",
        "after closed,closed,connected,connected,0",
        "send InvalidStateError: Failed to execute 'send' on 'RTCDataChannel': RTCDataChannel.readyState is not 'open'",
    ]);
}

/// 正文取自 `chrome156-rtc-3.txt` 与 `-13-errors.txt`。
#[tokio::test]
async fn webrtc_negotiation_errors_match_chrome() {
    let lines = rtc_lines(
        r#"const a = new RTCPeerConnection, b = new RTCPeerConnection; b.createDataChannel('x'); const offer = await b.createOffer();
        await T('answer', () => a.createAnswer());
        await T('srd answer', () => a.setRemoteDescription({ type: 'answer', sdp: offer.sdp }));
        await T('srd {}', () => a.setRemoteDescription({}));
        await T('srd bad', () => a.setRemoteDescription({ type: 'offer', sdp: 'abc' }));
        await T('no fp', () => a.setRemoteDescription({ type: 'offer', sdp: offer.sdp.replace(/a=fingerprint.*\r\n/g, '') }));
        await T('rollback', () => a.setLocalDescription({ type: 'rollback' }));
        await T('sld foreign', () => a.setLocalDescription(offer));
        await T('sld answer', () => a.setLocalDescription({ type: 'answer' }));
        await T('ice end', () => a.addIceCandidate(null));
        await T('ice early', () => a.addIceCandidate({ candidate: 'x', sdpMid: '0' }));
        await T('srd', async () => { await a.setRemoteDescription(offer); return [a.signalingState, a.remoteDescription.type, a.currentRemoteDescription, a.canTrickleIceCandidates, a.sctp.maxMessageSize]; });
        await T('ice bad', () => a.addIceCandidate({ candidate: 'x', sdpMid: '0' }));
        await T('ice no mid', () => a.addIceCandidate({ candidate: 'x' }));
        await T('undo', async () => { await a.setRemoteDescription({ type: 'rollback' }); return [a.signalingState, a.remoteDescription, a.sctp]; });
        await new Promise(done => a.createAnswer(done, error => { L.push('callback ' + error.message); done(); }));
        await T('policy', () => a.setConfiguration({ bundlePolicy: 'max-bundle' }));
        a.close(); await T('closed', () => a.createOffer());"#,
    )
    .await;
    assert_eq!(lines, [
        "answer InvalidStateError: Failed to execute 'createAnswer' on 'RTCPeerConnection': PeerConnection cannot create an answer in a state other than have-remote-offer or have-local-pranswer.",
        "srd answer InvalidStateError: Failed to execute 'setRemoteDescription' on 'RTCPeerConnection': Failed to set remote answer sdp: Called in wrong state: stable",
        "srd {} OperationError: Failed to execute 'setRemoteDescription' on 'RTCPeerConnection': Failed to parse SessionDescription.  ",
        "srd bad OperationError: Failed to execute 'setRemoteDescription' on 'RTCPeerConnection': Failed to parse SessionDescription. abc Expect line: v=",
        "no fp InvalidAccessError: Failed to execute 'setRemoteDescription' on 'RTCPeerConnection': Failed to set remote offer sdp: Called with SDP without DTLS fingerprint.",
        "rollback InvalidStateError: Failed to execute 'setLocalDescription' on 'RTCPeerConnection': Called in wrong signalingState: stable",
        "sld foreign InvalidModificationError: Failed to execute 'setLocalDescription' on 'RTCPeerConnection': The SDP does not match the previously generated SDP for this type",
        "sld answer InvalidStateError: Failed to execute 'setLocalDescription' on 'RTCPeerConnection': The type of the description does not match the expected signaling state.",
        "ice end undefined",
        "ice early InvalidStateError: Failed to execute 'addIceCandidate' on 'RTCPeerConnection': The remote description was null",
        "srd have-remote-offer,offer,,true,Infinity",
        "ice bad OperationError: Failed to execute 'addIceCandidate' on 'RTCPeerConnection': Error processing ICE candidate",
        "ice no mid TypeError: Failed to execute 'addIceCandidate' on 'RTCPeerConnection': Candidate missing values for both sdpMid and sdpMLineIndex",
        "undo stable,,",
        "callback PeerConnection cannot create an answer in a state other than have-remote-offer or have-local-pranswer.",
        "policy InvalidModificationError: Failed to execute 'setConfiguration' on 'RTCPeerConnection': Attempted to modify the PeerConnection's configuration in an unsupported way.",
        "closed InvalidStateError: Failed to execute 'createOffer' on 'RTCPeerConnection': The RTCPeerConnection's signalingState is 'closed'.",
    ]);
}

/// 收发器、远端轨道、参数与统计报告；字段取自 `chrome156-rtc-2.txt`、`-12-stats.txt`、`-14-parameters.txt`。
#[tokio::test]
async fn webrtc_answerer_exposes_tracks_parameters_and_statistics() {
    let lines = rtc_lines(
        r#"const a = new RTCPeerConnection, b = new RTCPeerConnection; wire(a, b);
        a.addTransceiver('audio'); a.addTransceiver('video', { direction: 'recvonly' }); a.createDataChannel('x');
        b.ontrack = event => L.push('track ' + [event.constructor.name, event.isTrusted, event.track.kind, event.track.label, event.track.muted, event.streams.length, event.transceiver.mid, event.transceiver.direction, event.receiver === event.transceiver.receiver, a.localDescription.sdp.includes(event.track.id)]);
        const empty = await new RTCPeerConnection().getStats(); L.push('empty ' + JSON.stringify([...empty.values()].map(item => Object.keys(item))));
        await connect(a, b); await new Promise(done => setTimeout(done, 60));
        for (const peer of [a, b]) L.push(peer.getTransceivers().map(item => [item.mid, item.direction, item.currentDirection, item.sender.transport === peer.sctp.transport]).join(' | '));
        const parameters = a.getSenders()[0].getParameters();
        L.push('sender ' + [Object.keys(parameters), parameters.codecs.length, JSON.stringify(parameters.codecs[0]), JSON.stringify(parameters.headerExtensions[0]), parameters.rtcp.reducedSize]);
        L.push('receiver ' + JSON.stringify(b.getReceivers()[1].getParameters()));
        const report = await a.getStats(); L.push('types ' + [...report.values()].map(item => item.type).sort());
        L.push('report ' + [report.size, report.get('P') === report.get('P'), report.has('zz'), report.get('zz'), report[Symbol.iterator] === report.entries, Object.prototype.toString.call(report.keys())]);
        const track = a.getReceivers()[0].track; L.push('receiver report ' + (await a.getStats(track)).size);
        await T('foreign', () => b.getStats(track)); await T('bad', () => b.getStats({}));"#,
    )
    .await;
    assert_eq!(lines, [
        r#"empty [["id","timestamp","type","dataChannelsClosed","dataChannelsOpened"]]"#,
        "track RTCTrackEvent,true,audio,remote audio,true,0,0,recvonly,true,true",
        "0,sendrecv,sendonly,true | 1,recvonly,inactive,true",
        "0,recvonly,recvonly,true | 1,recvonly,inactive,true",
        r#"sender codecs,headerExtensions,rtcp,encodings,transactionId,8,{"channels":2,"clockRate":48000,"mimeType":"audio/opus","sdpFmtpLine":"minptime=10;useinbandfec=1","payloadType":111},{"encrypted":false,"id":3,"uri":"http://www.ietf.org/id/draft-holmer-rmcat-transport-wide-cc-extensions-01"},true"#,
        r#"receiver {"codecs":[],"headerExtensions":[],"rtcp":{"reducedSize":false},"encodings":[]}"#,
        "types candidate-pair,certificate,certificate,codec,data-channel,local-candidate,outbound-rtp,peer-connection,remote-candidate,transport",
        "report 10,false,false,,true,[object RTCStatsReport Iterator]",
        "receiver report 0",
        "foreign InvalidAccessError: Failed to execute 'getStats' on 'RTCPeerConnection': There is no sender or receiver for the track.",
        "bad TypeError: Failed to execute 'getStats' on 'RTCPeerConnection': parameter 1 is not of type 'MediaStreamTrack'.",
    ]);
}

#[tokio::test]
async fn webrtc_signaling_surface_matches_chrome() {
    let mut vm = new_storage_test_vm("https://webrtc-surface.test/");

    vm.exec(
        r#"
        (() => {
          const descriptor = (owner, name) => {
            const value = Object.getOwnPropertyDescriptor(owner, name);
            return value && [
              value.enumerable,
              value.configurable,
              value.writable,
              typeof value.value,
              value.value?.name,
              value.value?.length,
              typeof value.get,
              typeof value.set,
            ];
          };
          const throwsTypeError = callback => {
            try {
              callback();
              return false;
            } catch (error) {
              return error instanceof TypeError;
            }
          };
          const configuration = {
            iceCandidatePoolSize: 1,
            iceServers: [
              { urls: "stun:stun.cloudflare.com:3478" },
              { urls: "stun:stun.l.google.com:19302" },
              { urls: "stun:stun1.l.google.com:19302" },
            ],
          };
          const peer = new RTCPeerConnection(configuration);
          const channel = peer.createDataChannel("");
          const events = [];
          for (const type of ["icegatheringstatechange", "icecandidate"]) {
            peer.addEventListener(type, event => events.push([
              event.type,
              peer.iceGatheringState,
              event.candidate === null,
            ]));
          }
          const audio = RTCRtpReceiver.getCapabilities("audio");
          const video = RTCRtpReceiver.getCapabilities("video");
          const offerPromise = peer.createOffer({
            offerToReceiveAudio: true,
            offerToReceiveVideo: true,
          });
          globalThis.__webrtcProbe = {
            constructor: [
              descriptor(window, "RTCPeerConnection"),
              RTCPeerConnection.name,
              RTCPeerConnection.length,
              Object.prototype.toString.call(RTCPeerConnection.prototype),
              Object.getPrototypeOf(RTCPeerConnection.prototype) === EventTarget.prototype,
              throwsTypeError(() => RTCPeerConnection()),
            ],
            receiver: [
              descriptor(window, "RTCRtpReceiver"),
              descriptor(RTCRtpReceiver, "getCapabilities"),
              throwsTypeError(() => new RTCRtpReceiver()),
              audio.codecs.length,
              audio.headerExtensions.length,
              audio.codecs[0].mimeType,
              video.codecs.length,
              video.headerExtensions.length,
              video.codecs[0].mimeType,
              RTCRtpReceiver.getCapabilities("bogus"),
            ],
            methodDescriptors: ["createDataChannel", "createOffer", "setLocalDescription", "close"]
              .map(name => [name, descriptor(RTCPeerConnection.prototype, name)]),
            initial: [
              Object.prototype.toString.call(peer),
              peer instanceof RTCPeerConnection,
              peer instanceof EventTarget,
              peer.signalingState,
              peer.iceGatheringState,
              peer.iceConnectionState,
              peer.connectionState,
              peer.localDescription,
              peer.currentLocalDescription,
              peer.pendingLocalDescription,
              Object.prototype.toString.call(channel),
              channel instanceof RTCDataChannel,
              channel instanceof EventTarget,
              channel.label,
              channel.ordered,
              channel.maxPacketLifeTime,
              channel.maxRetransmits,
              channel.protocol,
              channel.negotiated,
              channel.id,
              channel.readyState,
              channel.bufferedAmount,
              channel.binaryType,
            ],
            promiseTag: Object.prototype.toString.call(offerPromise),
            settled: false,
          };
          offerPromise
            .then(offer => {
              __webrtcProbe.offer = [
                Object.prototype.toString.call(offer),
                offer.constructor.name,
                offer.type,
                offer.sdp.includes("m=audio"),
                offer.sdp.includes("m=video"),
                offer.sdp.includes("m=application"),
              ];
              return peer.setLocalDescription(offer);
            })
            .then(value => {
              __webrtcProbe.setLocalResult = typeof value;
              __webrtcProbe.afterSetLocal = [
                peer.signalingState,
                peer.iceGatheringState,
                peer.iceConnectionState,
                peer.connectionState,
                peer.localDescription?.type,
                peer.currentLocalDescription,
                peer.pendingLocalDescription?.type,
                events,
              ];
              peer.close();
              __webrtcProbe.afterClose = [
                peer.signalingState,
                peer.iceGatheringState,
                peer.iceConnectionState,
                peer.connectionState,
              ];
              __webrtcProbe.settled = true;
            });
        })()
        "#,
        None,
    )
    .expect("WebRTC signaling probe should execute");
    settle(&mut vm).await;

    let result = vm
        .eval("JSON.stringify(globalThis.__webrtcProbe)")
        .expect("WebRTC signaling probe should be readable");
    let value: serde_json::Value =
        serde_json::from_str(&result).expect("WebRTC signaling probe should return JSON");

    assert_eq!(value["constructor"][1], "RTCPeerConnection");
    assert_eq!(value["constructor"][2], 0);
    assert_eq!(value["constructor"][3], "[object RTCPeerConnection]");
    assert_eq!(value["constructor"][4], true);
    assert_eq!(value["constructor"][5], true);
    assert_eq!(
        value["constructor"][0],
        serde_json::json!([
            false,
            true,
            true,
            "function",
            "RTCPeerConnection",
            0,
            "undefined",
            "undefined"
        ])
    );
    assert_eq!(value["receiver"][2], true);
    assert_eq!(value["receiver"][3], 8);
    assert_eq!(value["receiver"][4], 4);
    assert_eq!(value["receiver"][5], "audio/opus");
    assert_eq!(value["receiver"][6], 19);
    assert_eq!(value["receiver"][7], 11);
    assert_eq!(value["receiver"][8], "video/VP8");
    assert!(value["receiver"][9].is_null());
    assert_eq!(
        value["initial"],
        serde_json::json!([
            "[object RTCPeerConnection]",
            true,
            true,
            "stable",
            "new",
            "new",
            "new",
            null,
            null,
            null,
            "[object RTCDataChannel]",
            true,
            true,
            "",
            true,
            null,
            null,
            "",
            false,
            null,
            "connecting",
            0,
            "arraybuffer"
        ])
    );
    assert_eq!(value["promiseTag"], "[object Promise]");
    assert_eq!(
        value["offer"],
        serde_json::json!(["[object Object]", "Object", "offer", true, true, true])
    );
    assert_eq!(value["setLocalResult"], "undefined");
    assert_eq!(
        value["afterSetLocal"],
        serde_json::json!([
            "have-local-offer",
            "new",
            "new",
            "new",
            "offer",
            null,
            "offer",
            []
        ])
    );
    assert_eq!(
        value["afterClose"],
        serde_json::json!(["closed", "new", "closed", "closed"])
    );
    assert_eq!(value["settled"], true);

    for entry in value["methodDescriptors"]
        .as_array()
        .expect("WebRTC method descriptors")
    {
        let name = entry[0].as_str().expect("WebRTC method name");
        let descriptor = &entry[1];
        assert_eq!(descriptor[0], true, "{name} enumerable");
        assert_eq!(descriptor[1], true, "{name} configurable");
        assert_eq!(descriptor[2], true, "{name} writable");
        assert_eq!(descriptor[3], "function", "{name} value type");
        assert_eq!(descriptor[4], name, "{name} function name");
        assert_eq!(descriptor[5], usize::from(name == "createDataChannel"));
    }
}
