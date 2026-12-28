//! 协商会话：生成 offer 与 answer，并记录每个媒体段的协商结果。
//!
//! 只描述媒体能力，不建立真实连接；字段、顺序与编解码列表取自真 Chrome 154 与 156。

use std::fmt::Write as _;

use base64::Engine as _;
use serde::{Deserialize, Serialize};

use super::sdp::{Description, Section};

/// 一个收发器对应的媒体段。
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct Media {
    pub(super) video: bool,
    /// 页面要求的方向；`stopped` 表示页面已停用、等待协商。
    pub(super) direction: String,
    pub(super) mid: Option<String>,
    /// 最近一次协商确定的方向。
    pub(super) current: Option<String>,
    /// 最近一次写进本地描述的方向，用来判断是否需要重新协商。
    agreed: Option<String>,
    /// 停用已经协商完成，收发器不再列出。
    pub(super) removed: bool,
    /// 由 `addTrack()` 创建，可与对端的同类段配对。
    pub(super) from_track: bool,
    pub(super) track: String,
    /// 所属媒体流；没有时为 `-`。
    pub(super) stream: String,
    pub(super) ssrc: [u32; 2],
    /// 协商确定的编解码与扩展头（编号与 URI）；协商前为空。
    pub(super) codecs: Vec<Codec>,
    headers: Vec<(String, String)>,
}

/// 协商确定的一种编解码。
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct Codec {
    pub(super) payload: u8,
    pub(super) mime: String,
    pub(super) clock: u32,
    /// 声道数；视频没有该字段。
    pub(super) channels: Option<u32>,
    pub(super) parameters: String,
}

/// 本端收集到的一个候选。
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct Candidate {
    pub(super) mid: String,
    pub(super) port: u16,
    /// 统计报告中的编号。
    pub(super) id: String,
    /// 写进 SDP 的完整正文，以 `candidate:` 开头。
    pub(super) text: String,
}

/// 接通后选中的对端信息。
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct Remote {
    pub(super) certificate: String,
    pub(super) fingerprint: String,
    pub(super) foundation: String,
    pub(super) ufrag: String,
    pub(super) port: u16,
    pub(super) id: String,
}

/// 一个连接在多次协商之间保留的状态，以 JSON 保存在连接对象的私有槽里。
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(super) struct Session {
    id: u64,
    version: u64,
    next_mid: u32,
    /// Base64 编码的 DER 证书。
    pub(super) certificate: String,
    pub(super) fingerprint: String,
    pub(super) cname: String,
    pub(super) foundation: u32,
    /// 设置本地描述后固定下来的 ICE 用户名片段与口令。
    pub(super) ice: Option<(String, String)>,
    pub(super) media: Vec<Media>,
    pub(super) data_mid: Option<String>,
    /// 已协商的段顺序；重新协商时不得改变。
    order: Vec<String>,
    /// 应答生效后所有段共用第一段的传输。
    pub(super) bundled: bool,
    /// 首次协商时本端是否为发起方。
    pub(super) offerer: Option<bool>,
    /// 页面要求重启 ICE，下一次 offer 换新凭据。
    pub(super) restart: bool,
    pub(super) candidates: Vec<Candidate>,
    pub(super) remote: Option<Remote>,
}

/// SDP 中的一个段在会话里的位置。
#[derive(Clone, Copy, PartialEq)]
enum Slot { Media(usize), Data }

/// 安全随机字节；随机源不可用时返回 None。
fn random<const N: usize>() -> Option<[u8; N]> {
    let mut bytes = [0; N];
    moli_crypto::fill_secure_random(&mut bytes).ok()?;
    Some(bytes)
}

/// 指定长度的 Base64 字符串，ICE 凭据、cname 与统计编号使用同一字符集。
pub(super) fn random_text<const N: usize>(length: usize) -> Option<String> {
    let mut text = base64::engine::general_purpose::STANDARD_NO_PAD.encode(random::<N>()?);
    text.truncate(length);
    Some(text)
}

/// 动态端口范围内的随机端口。
pub(super) fn random_port() -> Option<u16> { Some(u16::from_le_bytes(random()?) | 0xc000) }

/// 随机版本 4 UUID。
pub(super) fn random_uuid() -> Option<String> { Some(uuid::Builder::from_random_bytes(random()?).into_uuid().to_string()) }

/// 从对端角度看的方向。
pub(super) fn reversed(direction: &str) -> &'static str {
    match direction { "sendonly" => "recvonly", "recvonly" => "sendonly", "inactive" => "inactive", _ => "sendrecv" }
}

pub(super) fn sends(direction: &str) -> bool { matches!(direction, "sendrecv" | "sendonly") }
pub(super) fn receives(direction: &str) -> bool { matches!(direction, "sendrecv" | "recvonly") }

/// 由能否发送、能否接收得到方向。
pub(super) fn direction_of(send: bool, receive: bool) -> &'static str {
    match (send, receive) { (true, true) => "sendrecv", (true, false) => "sendonly", (false, true) => "recvonly", (false, false) => "inactive" }
}

impl Session {
    /// 创建会话；会话号为 63 位正整数，证书在连接存续期间不变。随机源不可用时返回 None。
    pub(super) fn new(now_millis: f64) -> Option<Self> {
        let (certificate, fingerprint) = super::certificate::self_signed(now_millis)?;
        let certificate = base64::engine::general_purpose::STANDARD.encode(certificate);
        Some(Self { id: u64::from_le_bytes(random()?) >> 1, version: 2, certificate, fingerprint, cname: random_text::<12>(16)?, foundation: u32::from_le_bytes(random()?), ..Self::default() })
    }

    /// 登记一个收发器；`direction` 必须是已校验的枚举值，`track` 缺省时随机生成标识。
    pub(super) fn add_media(&mut self, video: bool, direction: &str, track: Option<String>) -> Option<()> {
        let track = match track { Some(track) => track, None => random_uuid()? };
        let ssrc = [u32::from_le_bytes(random()?), u32::from_le_bytes(random()?)];
        self.media.push(Media { video, direction: direction.to_owned(), mid: None, current: None, agreed: None, removed: false, from_track: false, track, stream: "-".to_owned(), ssrc, codecs: Vec::new(), headers: Vec::new() });
        Some(())
    }

    fn slot(&self, mid: &str) -> Option<Slot> {
        if self.data_mid.as_deref() == Some(mid) { return Some(Slot::Data); }
        self.media.iter().position(|media| media.mid.as_deref() == Some(mid)).map(Slot::Media)
    }

    /// 会话级各行；每次生成描述时版本号加一。
    fn header(&mut self, bundle: &[String], streams: &str) -> String {
        let mut sdp = format!("v=0\r\no=- {} {} IN IP4 127.0.0.1\r\ns=-\r\nt=0 0\r\n", self.id, self.version);
        self.version += 1;
        if !bundle.is_empty() { let _ = write!(sdp, "a=group:BUNDLE {}\r\n", bundle.join(" ")); }
        let _ = write!(sdp, "a=extmap-allow-mixed\r\na=msid-semantic: WMS{streams}\r\n");
        sdp
    }

    /// 会发送的媒体流标识，去重后每个前加空格。
    fn streams<'a>(media: impl Iterator<Item = &'a Media>) -> String {
        let mut known = Vec::new();
        for media in media { if media.stream != "-" && !known.contains(&media.stream.as_str()) { known.push(media.stream.as_str()); } }
        known.iter().map(|stream| format!(" {stream}")).collect()
    }

    fn transport(&self, mid: &str, ice: &(String, String), setup: &str) -> String {
        format!("a=ice-ufrag:{}\r\na=ice-pwd:{}\r\na=ice-options:trickle\r\na=fingerprint:sha-256 {}\r\na=setup:{setup}\r\na=mid:{mid}\r\n", ice.0, ice.1, self.fingerprint)
    }

    /// 该段已收集的候选行。
    fn candidate_lines(&self, mid: &str, ice: &(String, String)) -> String {
        if self.ice.as_ref() != Some(ice) { return String::new(); }
        self.candidates.iter().filter(|candidate| candidate.mid == mid).map(|candidate| format!("a={}\r\n", candidate.text)).collect()
    }

    fn data_section(&self, mid: &str, ice: &(String, String), setup: &str, port: u32) -> String {
        format!("m=application {port} UDP/DTLS/SCTP webrtc-datachannel\r\nc=IN IP4 0.0.0.0\r\n{}{}a=sctp-port:5000\r\na=max-message-size:262144\r\n", self.candidate_lines(mid, ice), self.transport(mid, ice, setup))
    }

    /// 生成一次 offer。未设置本地描述时每次更换 ICE 凭据并继续递增 mid，与 Chrome 相同；`restart` 强制更换凭据。
    pub(super) fn offer(&mut self, data: bool, restart: bool) -> Option<String> {
        let ice = match &self.ice { Some(ice) if !restart && !self.restart => ice.clone(), _ => (random_text::<3>(4)?, random_text::<18>(24)?) };
        let mut slots = self.order.iter().filter_map(|mid| self.slot(mid)).collect::<Vec<_>>();
        for (index, media) in self.media.iter().enumerate() { if !slots.contains(&Slot::Media(index)) && media.direction != "stopped" { slots.push(Slot::Media(index)); } }
        if data && !slots.contains(&Slot::Data) { slots.push(Slot::Data); }
        let mut next_mid = self.next_mid;
        let mids = slots.iter().map(|slot| {
            let known = match slot { Slot::Media(index) => &self.media[*index].mid, Slot::Data => &self.data_mid };
            known.clone().unwrap_or_else(|| { next_mid += 1; (next_mid - 1).to_string() })
        }).collect::<Vec<_>>();
        self.next_mid = next_mid;
        let stopped = |slot: &Slot| matches!(slot, Slot::Media(index) if self.media[*index].direction == "stopped");
        let bundle = slots.iter().zip(&mids).filter(|(slot, _)| !stopped(slot)).map(|(_, mid)| mid.clone()).collect::<Vec<_>>();
        let streams = Self::streams(slots.iter().filter_map(|slot| match slot { Slot::Media(index) => Some(&self.media[*index]), Slot::Data => None }).filter(|media| sends(&media.direction)));
        let mut sdp = self.header(&bundle, &streams);
        let mut extensions = Vec::new();
        for (slot, mid) in slots.iter().zip(&mids) {
            match slot {
                Slot::Data => sdp.push_str(&self.data_section(mid, &ice, "actpass", 9)),
                Slot::Media(index) => {
                    let media = &self.media[*index];
                    let direction = if media.direction == "stopped" { "inactive" } else { media.direction.as_str() };
                    let table = if media.video { VIDEO_EXTENSIONS } else { AUDIO_EXTENSIONS };
                    let headers = table.iter().map(|(preferred, uri)| format!("a=extmap:{} {uri}\r\n", extension_id(&mut extensions, *preferred, uri))).collect::<String>();
                    let transport = self.candidate_lines(mid, &ice) + &self.transport(mid, &ice, "actpass");
                    media.write(&mut sdp, if media.direction == "stopped" { 0 } else { 9 }, &transport, &headers, direction, &offered_codecs(media.video, direction), &self.cname);
                }
            }
        }
        Some(sdp)
    }

    /// 按对端的 offer 生成 answer：段顺序、编号与扩展头编号都沿用对端的。
    pub(super) fn answer(&mut self, offer: &Description) -> Option<String> {
        let ice = match &self.ice { Some(ice) if !self.restart => ice.clone(), _ => (random_text::<3>(4)?, random_text::<18>(24)?) };
        let mut bundle = Vec::new();
        let mut sections = String::new();
        let mut sending = Vec::new();
        for (index, section) in offer.sections.iter().enumerate() {
            let mid = section.mid(index);
            let setup = if offer.inherited(section, "setup") == Some("active") { "passive" } else { "active" };
            if section.is_data() {
                if section.port != 0 { bundle.push(mid.clone()); }
                sections.push_str(&self.data_section(&mid, &ice, setup, if section.port == 0 { 0 } else { 9 }));
                continue;
            }
            let Some(media) = self.media.iter().find(|media| media.mid.as_deref() == Some(mid.as_str())) else { continue };
            let direction = direction_of(sends(&media.direction) && receives(section.direction()), receives(&media.direction) && sends(section.direction()));
            let codecs = common_codecs(section, media.video, direction);
            let rejected = section.port == 0 || media.direction == "stopped" || codecs.0.is_empty();
            if !rejected { bundle.push(mid.clone()); }
            let table = if media.video { VIDEO_EXTENSIONS } else { AUDIO_EXTENSIONS };
            let headers = section.lines.iter().filter_map(|line| line.strip_prefix("a=extmap:")?.split_once(' ')).filter(|(_, uri)| table.iter().any(|(_, known)| known == uri)).map(|(id, uri)| format!("a=extmap:{} {uri}\r\n", id.split('/').next().unwrap_or(id))).collect::<String>();
            let transport = self.candidate_lines(&mid, &ice) + &self.transport(&mid, &ice, setup);
            media.write(&mut sections, if rejected { 0 } else { 9 }, &transport, &headers, direction, &codecs, &self.cname);
            if sends(direction) { sending.push(media); }
        }
        let streams = Self::streams(sending.into_iter());
        Some(self.header(&bundle, &streams) + &sections)
    }

    /// 应用本地描述：固定 mid、段顺序与 ICE 凭据，之后的描述复用它们。
    pub(super) fn apply_local(&mut self, description: &Description) {
        let mut order = Vec::with_capacity(description.sections.len());
        for (index, section) in description.sections.iter().enumerate() {
            let mid = section.mid(index);
            if section.is_data() { self.data_mid = Some(mid.clone()); } else {
                let video = section.kind == "video";
                let position = self.media.iter().position(|media| media.mid.as_deref() == Some(mid.as_str())).or_else(|| self.media.iter().position(|media| media.mid.is_none() && media.video == video && media.direction != "stopped"));
                if let Some(position) = position {
                    let media = &mut self.media[position];
                    media.mid = Some(mid.clone());
                    media.agreed = Some(media.direction.clone());
                }
            }
            order.push(mid);
        }
        self.reserve(&order);
        self.order = order;
        if let Some(ice) = description.credentials() {
            if self.ice.as_ref() != Some(&ice) { self.candidates.clear(); }
            self.ice = Some(ice);
            self.restart = false;
        }
    }

    /// 避开已被占用的数字 mid。
    fn reserve(&mut self, mids: &[String]) {
        for mid in mids { if let Ok(mid) = mid.parse::<u32>() { self.next_mid = self.next_mid.max(mid.saturating_add(1)); } }
    }

    /// 应用对端的 offer：为每个媒体段配对或新建收发器，返回新建项的下标。
    pub(super) fn apply_remote_offer(&mut self, description: &Description) -> Option<Vec<usize>> {
        let mut created = Vec::new();
        let mut order = Vec::with_capacity(description.sections.len());
        for (index, section) in description.sections.iter().enumerate() {
            let mid = section.mid(index);
            order.push(mid.clone());
            if section.is_data() { self.data_mid = Some(mid); continue; }
            let video = section.kind == "video";
            if !video && section.kind != "audio" || self.media.iter().any(|media| media.mid.as_deref() == Some(mid.as_str())) { continue; }
            let paired = self.media.iter().position(|media| media.mid.is_none() && media.from_track && media.video == video && media.direction != "stopped");
            let position = match paired {
                Some(position) => position,
                None => { self.add_media(video, "recvonly", None)?; created.push(self.media.len() - 1); self.media.len() - 1 }
            };
            self.media[position].mid = Some(mid);
        }
        self.reserve(&order);
        self.order = order;
        Some(created)
    }

    /// 应用 answer（`local` 表示由本端生成），确定各段的最终方向。`provisional` 为临时应答，停用不生效。
    pub(super) fn apply_answer(&mut self, answer: &Description, local: bool, provisional: bool) {
        for (index, section) in answer.sections.iter().enumerate() {
            let mid = section.mid(index);
            let Some(media) = self.media.iter_mut().find(|media| media.mid.as_deref() == Some(mid.as_str())) else { continue };
            let direction = if local { section.direction() } else { reversed(section.direction()) };
            media.current = Some(direction.to_owned());
            media.codecs = section_codecs(section);
            media.headers = section.lines.iter().filter_map(|line| line.strip_prefix("a=extmap:")?.split_once(' ')).map(|(id, uri)| (id.to_owned(), uri.to_owned())).collect();
            media.headers.sort_by(|left, right| left.1.cmp(&right.1));
            if section.port == 0 && !provisional { media.removed = true; media.direction = "stopped".to_owned(); media.current = Some("stopped".to_owned()); }
        }
        if !provisional { self.bundled = true; }
        self.offerer.get_or_insert(!local);
    }

    /// `getParameters()` 中编解码与扩展头两个数组的内容。
    pub(super) fn negotiated_parameters(&self, index: usize) -> (String, String) {
        let Some(media) = self.media.get(index) else { return Default::default() };
        let text = |value: &str| serde_json::Value::from(value).to_string();
        let codecs = media.codecs.iter().map(|codec| {
            let channels = codec.channels.map_or_else(String::new, |channels| format!(r#""channels":{channels},"#));
            let line = if codec.parameters.is_empty() { String::new() } else { format!(r#""sdpFmtpLine":{},"#, text(&codec.parameters)) };
            format!(r#"{{{channels}"clockRate":{},"mimeType":{},{line}"payloadType":{}}}"#, codec.clock, text(&codec.mime), codec.payload)
        }).collect::<Vec<_>>();
        let headers = media.headers.iter().map(|(id, uri)| format!(r#"{{"encrypted":false,"id":{},"uri":{}}}"#, id.split('/').next().and_then(|id| id.parse::<u32>().ok()).unwrap_or(0), text(uri))).collect::<Vec<_>>();
        (codecs.join(","), headers.join(","))
    }

    /// 当前状态是否需要重新协商；`data` 表示页面建过数据通道。
    pub(super) fn needs_negotiation(&self, data: bool) -> bool {
        self.restart || data && self.data_mid.is_none() || self.media.iter().any(|media| !media.removed && if media.mid.is_none() { media.direction != "stopped" } else { media.agreed.as_deref() != Some(media.direction.as_str()) })
    }
}

const AUDIO_EXTENSIONS: &[(u8, &str)] = &[
    (1, "urn:ietf:params:rtp-hdrext:ssrc-audio-level"),
    (2, "http://www.webrtc.org/experiments/rtp-hdrext/abs-send-time"),
    (3, "http://www.ietf.org/id/draft-holmer-rmcat-transport-wide-cc-extensions-01"),
    (4, "urn:ietf:params:rtp-hdrext:sdes:mid"),
];
const VIDEO_EXTENSIONS: &[(u8, &str)] = &[
    (1, "urn:ietf:params:rtp-hdrext:toffset"),
    (2, "http://www.webrtc.org/experiments/rtp-hdrext/abs-send-time"),
    (3, "urn:3gpp:video-orientation"),
    (4, "http://www.ietf.org/id/draft-holmer-rmcat-transport-wide-cc-extensions-01"),
    (5, "http://www.webrtc.org/experiments/rtp-hdrext/playout-delay"),
    (6, "http://www.webrtc.org/experiments/rtp-hdrext/video-content-type"),
    (7, "http://www.webrtc.org/experiments/rtp-hdrext/video-timing"),
    (8, "http://www.webrtc.org/experiments/rtp-hdrext/color-space"),
    (9, "urn:ietf:params:rtp-hdrext:sdes:mid"),
    (10, "urn:ietf:params:rtp-hdrext:sdes:rtp-stream-id"),
    (11, "urn:ietf:params:rtp-hdrext:sdes:repaired-rtp-stream-id"),
];
const AUDIO_CODECS: &str = "a=rtpmap:111 opus/48000/2\r\na=rtcp-fb:111 transport-cc\r\na=fmtp:111 minptime=10;useinbandfec=1\r\na=rtpmap:63 red/48000/2\r\na=fmtp:63 111/111\r\na=rtpmap:9 G722/8000\r\na=rtpmap:0 PCMU/8000\r\na=rtpmap:8 PCMA/8000\r\na=rtpmap:13 CN/8000\r\na=rtpmap:110 telephone-event/48000\r\na=rtpmap:126 telephone-event/8000\r\n";
/// 视频编码：负载号、重传负载号、名称、参数；`receive_only` 为真的只出现在 recvonly 段。
const VIDEO_CODECS: &[(u8, u8, &str, &str, bool)] = &[
    (96, 97, "VP8", "", false),
    (98, 99, "VP9", "profile-id=0", false),
    (100, 101, "VP9", "profile-id=2", false),
    (35, 36, "VP9", "profile-id=1", true),
    (37, 38, "VP9", "profile-id=3", true),
    (102, 103, "H264", "level-asymmetry-allowed=1;packetization-mode=1;profile-level-id=42001f", false),
    (104, 107, "H264", "level-asymmetry-allowed=1;packetization-mode=0;profile-level-id=42001f", false),
    (108, 109, "H264", "level-asymmetry-allowed=1;packetization-mode=1;profile-level-id=42e01f", false),
    (114, 115, "H264", "level-asymmetry-allowed=1;packetization-mode=0;profile-level-id=42e01f", false),
    (116, 117, "H264", "level-asymmetry-allowed=1;packetization-mode=1;profile-level-id=4d001f", false),
    (39, 40, "H264", "level-asymmetry-allowed=1;packetization-mode=0;profile-level-id=4d001f", false),
    (41, 42, "H264", "level-asymmetry-allowed=1;packetization-mode=1;profile-level-id=f4001f", true),
    (43, 44, "H264", "level-asymmetry-allowed=1;packetization-mode=0;profile-level-id=f4001f", true),
    (45, 46, "AV1", "level-idx=5;profile=0;tier=0", false),
    (47, 48, "AV1", "level-idx=5;profile=1;tier=0", true),
];

/// 为扩展头分配编号：同一 URI 复用已有编号，默认编号被占用时从 14 向下找空位。
fn extension_id(used: &mut Vec<(u8, &'static str)>, preferred: u8, uri: &'static str) -> u8 {
    if let Some((id, _)) = used.iter().find(|(_, known)| *known == uri) { return *id; }
    let taken = |id: u8| used.iter().any(|(known, _)| *known == id);
    let id = if taken(preferred) { (1..=14).rev().find(|id| !taken(*id)).unwrap_or(preferred) } else { preferred };
    used.push((id, uri));
    id
}

/// 一个段的编解码内容：`m=` 行的负载号与各行属性。
type Codecs = (String, String);

/// 本端 offer 的编解码列表。
fn offered_codecs(video: bool, direction: &str) -> Codecs {
    if !video { return (" 111 63 9 0 8 13 110 126".to_owned(), AUDIO_CODECS.to_owned()); }
    let (mut payloads, mut lines) = Codecs::default();
    let receive_only = !sends(direction);
    let mut codecs = VIDEO_CODECS.iter().filter(|codec| receive_only || !codec.4).collect::<Vec<_>>();
    // 发送端能力表把 VP9 排在 H264 与 AV1 之后。
    if !receive_only { codecs.sort_by_key(|codec| match codec.2 { "VP8" => 0, "VP9" => 2, _ => 1 }); }
    for (payload, rtx, name, parameters, _) in codecs {
        let _ = write!(payloads, " {payload} {rtx}");
        let _ = write!(lines, "a=rtpmap:{payload} {name}/90000\r\n");
        for feedback in VIDEO_FEEDBACK { let _ = write!(lines, "a=rtcp-fb:{payload} {feedback}\r\n"); }
        if !parameters.is_empty() { let _ = write!(lines, "a=fmtp:{payload} {parameters}\r\n"); }
        let _ = write!(lines, "a=rtpmap:{rtx} rtx/90000\r\na=fmtp:{rtx} apt={payload}\r\n");
    }
    payloads.push_str(" 118 119 120");
    lines.push_str("a=rtpmap:118 red/90000\r\na=rtpmap:119 rtx/90000\r\na=fmtp:119 apt=118\r\na=rtpmap:120 ulpfec/90000\r\n");
    if receive_only {
        payloads.push_str(" 49");
        lines.push_str("a=rtpmap:49 flexfec-03/90000\r\na=rtcp-fb:49 goog-remb\r\na=rtcp-fb:49 transport-cc\r\na=fmtp:49 repair-window=10000000\r\n");
    }
    (payloads, lines)
}

const VIDEO_FEEDBACK: [&str; 5] = ["goog-remb", "transport-cc", "ccm fir", "nack", "nack pli"];

/// `fmtp` 参数中指定名称的值。
fn parameter<'a>(parameters: &'a str, name: &str) -> Option<&'a str> { parameters.split(';').find_map(|item| item.trim().split_once('=').filter(|(key, _)| *key == name).map(|(_, value)| value)) }

/// 应答段列出的编解码。
fn section_codecs(section: &Section) -> Vec<Codec> {
    section.payloads.iter().filter_map(|payload| {
        let find = |name: &str| section.lines.iter().find_map(|line| line.strip_prefix("a=")?.strip_prefix(name)?.strip_prefix(':')?.strip_prefix(payload.as_str())?.strip_prefix(' '));
        let mut fields = find("rtpmap")?.split('/');
        let (name, clock) = (fields.next()?, fields.next()?.parse().ok()?);
        let audio = section.kind == "audio";
        let channels = if audio { Some(fields.next().and_then(|channels| channels.parse().ok()).unwrap_or(1)) } else { None };
        Some(Codec { payload: payload.parse().ok()?, mime: format!("{}/{name}", section.kind), clock, channels, parameters: find("fmtp").unwrap_or_default().to_owned() })
    }).collect()
}

/// 双方都支持的编解码，顺序与编号沿用对端的 offer；没有共同项时负载号为空。
fn common_codecs(section: &Section, video: bool, direction: &str) -> Codecs {
    let (mut payloads, mut lines) = Codecs::default();
    let mut kept = Vec::new();
    for payload in &section.payloads {
        let find = |name: &str| section.lines.iter().find_map(|line| line.strip_prefix("a=")?.strip_prefix(name)?.strip_prefix(':')?.strip_prefix(payload.as_str())?.strip_prefix(' '));
        let codec = find("rtpmap").unwrap_or(match payload.as_str() { "0" => "PCMU/8000", "8" => "PCMA/8000", "9" => "G722/8000", "13" => "CN/8000", _ => "" });
        let (name, parameters) = (codec.split('/').next().unwrap_or_default(), find("fmtp").unwrap_or_default());
        // 只能接收的编码在需要发送或不收不发时不列出。
        let known = |same: &dyn Fn(&str) -> bool| VIDEO_CODECS.iter().any(|codec| codec.2.eq_ignore_ascii_case(name) && (direction == "recvonly" || !codec.4) && same(codec.3));
        let supported = if video {
            match name.to_ascii_uppercase().as_str() {
                "VP8" | "RED" | "ULPFEC" => true,
                "RTX" => parameter(parameters, "apt").is_some_and(|target| kept.iter().any(|known| *known == target)),
                "VP9" => known(&|local| parameter(local, "profile-id") == Some(parameter(parameters, "profile-id").unwrap_or("0"))),
                "AV1" => known(&|local| parameter(local, "profile") == Some(parameter(parameters, "profile").unwrap_or("0"))),
                "H264" => known(&|local| {
                    let profile = |text| parameter(text, "profile-level-id").and_then(|value| value.get(..4)).unwrap_or("42e0").to_ascii_lowercase();
                    parameter(local, "packetization-mode") == Some(parameter(parameters, "packetization-mode").unwrap_or("0")) && profile(local) == profile(parameters)
                }),
                "FLEXFEC-03" => direction == "recvonly",
                _ => false,
            }
        } else { matches!(codec, "opus/48000/2" | "red/48000/2" | "G722/8000" | "PCMU/8000" | "PCMA/8000" | "CN/8000" | "telephone-event/48000" | "telephone-event/8000") };
        if !supported { continue; }
        kept.push(payload.as_str());
        let _ = write!(payloads, " {payload}");
        let _ = write!(lines, "a=rtpmap:{payload} {codec}\r\n");
        for feedback in section.lines.iter().filter_map(|line| line.strip_prefix("a=rtcp-fb:")?.strip_prefix(payload.as_str())?.strip_prefix(' ')) {
            if VIDEO_FEEDBACK.contains(&feedback) { let _ = write!(lines, "a=rtcp-fb:{payload} {feedback}\r\n"); }
        }
        if !parameters.is_empty() { let _ = write!(lines, "a=fmtp:{payload} {parameters}\r\n"); }
    }
    (payloads, lines)
}

impl Media {
    /// 写出一个音频或视频段；`transport` 含候选、凭据与 mid，`headers` 为扩展头各行。
    #[allow(clippy::too_many_arguments)]
    fn write(&self, sdp: &mut String, port: u32, transport: &str, headers: &str, direction: &str, codecs: &Codecs, cname: &str) {
        let (stream, track) = (&self.stream, &self.track);
        let _ = write!(sdp, "m={} {port} UDP/TLS/RTP/SAVPF{}\r\nc=IN IP4 0.0.0.0\r\na=rtcp:9 IN IP4 0.0.0.0\r\n{transport}{headers}a={direction}\r\n", if self.video { "video" } else { "audio" }, if codecs.0.is_empty() { " 0" } else { codecs.0.as_str() });
        if sends(direction) { let _ = write!(sdp, "a=msid:{stream} {track}\r\n"); }
        sdp.push_str("a=rtcp-mux\r\na=rtcp-rsize\r\na=rtcp-xr:rcvr-rtt=all\r\n");
        sdp.push_str(&codecs.1);
        if sends(direction) {
            let sources = &self.ssrc[..if self.video { 2 } else { 1 }];
            if let [first, second] = sources { let _ = write!(sdp, "a=ssrc-group:FID {first} {second}\r\n"); }
            for source in sources { let _ = write!(sdp, "a=ssrc:{source} cname:{cname}\r\na=ssrc:{source} msid:{stream} {track}\r\n"); }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::sdp::parse;
    use super::*;

    /// 固定随机字段后返回 offer 的行。
    fn lines(session: &mut Session, data: bool) -> Vec<String> { session.offer(data, false).unwrap().lines().map(str::to_owned).collect() }

    #[test]
    fn data_only_offer_has_one_bundled_section() {
        let mut session = Session::new(0.0).unwrap();
        let offer = lines(&mut session, true);
        assert_eq!(offer[4], "a=group:BUNDLE 0");
        assert!(offer[1].ends_with(" 2 IN IP4 127.0.0.1"));
        assert_eq!(offer.last().unwrap(), "a=max-message-size:262144");
        assert_eq!(offer.len(), 17);
        assert_eq!(lines(&mut Session::new(0.0).unwrap(), false).len(), 6);
    }

    /// 未提交时 mid 继续递增；提交本地描述后 mid 与 ICE 凭据固定。
    #[test]
    fn local_description_freezes_mid_and_ice() {
        let mut session = Session::new(0.0).unwrap();
        let first = session.offer(true, false).unwrap();
        assert!(session.offer(true, false).unwrap().contains("a=group:BUNDLE 1\r\n"));
        session.apply_local(&parse(&first).unwrap());
        let after = session.offer(true, false).unwrap();
        assert_eq!(after.lines().skip(2).collect::<Vec<_>>(), first.lines().skip(2).collect::<Vec<_>>());
        assert!(after.lines().nth(1).unwrap().contains(" 4 IN IP4 "));
    }

    /// 音频在前时视频扩展头改号，单独的视频段使用默认编号；收发与只收的编码表不同。
    #[test]
    fn media_sections_follow_chrome_tables() {
        let mut session = Session::new(0.0).unwrap();
        session.add_media(false, "sendrecv", None).unwrap();
        session.add_media(true, "sendrecv", None).unwrap();
        let offer = session.offer(false, false).unwrap();
        assert!(offer.contains("m=video 9 UDP/TLS/RTP/SAVPF 96 97 102 103 104 107 108 109 114 115 116 117 39 40 45 46 98 99 100 101 118 119 120\r\n"));
        assert!(offer.contains("a=extmap:14 urn:ietf:params:rtp-hdrext:toffset\r\n") && offer.contains("a=extmap:13 urn:3gpp:video-orientation\r\n"));
        let mut session = Session::new(0.0).unwrap();
        session.add_media(true, "recvonly", None).unwrap();
        let offer = session.offer(true, false).unwrap();
        assert!(offer.contains("SAVPF 96 97 98 99 100 101 35 36 37 38 102 103 104 107 108 109 114 115 116 117 39 40 41 42 43 44 45 46 47 48 118 119 120 49\r\n"));
        assert!(offer.contains("a=extmap:9 urn:ietf:params:rtp-hdrext:sdes:mid\r\n") && !offer.contains("a=ssrc:"));
        assert!(offer.find("m=video").unwrap() < offer.find("m=application").unwrap());
    }

    /// 应答沿用对端的段顺序与编号；方向、编码表与 Chrome 156 相同。
    #[test]
    fn answer_follows_the_remote_offer() {
        let (mut offerer, mut answerer) = (Session::new(0.0).unwrap(), Session::new(0.0).unwrap());
        offerer.add_media(false, "sendrecv", None).unwrap();
        offerer.add_media(true, "recvonly", None).unwrap();
        let offer = parse(&offerer.offer(true, false).unwrap()).unwrap();
        offerer.apply_local(&offer);
        assert_eq!(answerer.apply_remote_offer(&offer).unwrap(), [0, 1]);
        let answer = answerer.answer(&offer).unwrap();
        assert!(answer.contains("a=group:BUNDLE 0 1 2\r\n") && answer.contains("a=setup:active\r\n") && !answer.contains("a=ssrc:"));
        assert!(answer.contains("m=audio 9 UDP/TLS/RTP/SAVPF 111 63 9 0 8 13 110 126\r\n") && answer.contains("a=recvonly\r\n"));
        // 视频段不收不发，只列能发送的编码，顺序沿用对端。
        assert!(answer.contains("m=video 9 UDP/TLS/RTP/SAVPF 96 97 98 99 100 101 102 103 104 107 108 109 114 115 116 117 39 40 45 46 118 119 120\r\n") && answer.contains("a=inactive\r\n"));
        assert!(answer.contains("a=extmap:14 urn:ietf:params:rtp-hdrext:toffset\r\n") && answer.contains("a=fmtp:97 apt=96\r\n"));
        let answer = parse(&answer).unwrap();
        answerer.apply_local(&answer);
        answerer.apply_answer(&answer, true, false);
        offerer.apply_answer(&answer, false, false);
        let directions = |session: &Session| session.media.iter().map(|media| media.current.clone().unwrap()).collect::<Vec<_>>();
        assert_eq!((directions(&offerer), directions(&answerer)), (vec!["sendonly".to_owned(), "inactive".to_owned()], vec!["recvonly".to_owned(), "inactive".to_owned()]));
        assert!(!offerer.needs_negotiation(true) && !answerer.needs_negotiation(false));
        assert_eq!((offerer.offerer, answerer.offerer), (Some(true), Some(false)));
    }

    /// 停用的段端口写 0 并移出合并组；之后新增的段排在已协商的段后面。
    #[test]
    fn renegotiation_keeps_the_section_order() {
        let mut session = Session::new(0.0).unwrap();
        session.add_media(false, "sendrecv", None).unwrap();
        let offer = parse(&session.offer(true, false).unwrap()).unwrap();
        session.apply_local(&offer);
        session.add_media(true, "sendrecv", None).unwrap();
        session.media[0].direction = "stopped".to_owned();
        assert!(session.needs_negotiation(true));
        let offer = session.offer(true, false).unwrap();
        assert!(offer.contains("a=group:BUNDLE 1 2\r\n") && offer.contains("m=audio 0 UDP/TLS/RTP/SAVPF"));
        assert!(offer.find("m=application").unwrap() < offer.find("m=video").unwrap());
        let restarted = session.offer(true, true).unwrap();
        assert_ne!(parse(&restarted).unwrap().credentials(), parse(&offer).unwrap().credentials());
    }
}
