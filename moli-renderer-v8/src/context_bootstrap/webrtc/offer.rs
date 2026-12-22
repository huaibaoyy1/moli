//! 生成 `createOffer()` 的 SDP。只描述媒体能力，不建立真实连接；字段、顺序与编解码列表取自真 Chrome 154。

use std::fmt::Write as _;

use base64::Engine as _;
use serde::{Deserialize, Serialize};

/// 一个收发器对应的媒体段。
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct Media {
    pub(super) video: bool,
    pub(super) direction: String,
    pub(super) mid: Option<u32>,
    track: String,
    ssrc: [u32; 2],
}

/// 一个连接在多次协商之间保留的状态，以 JSON 保存在连接对象的私有槽里。
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(super) struct Session {
    id: u64,
    version: u64,
    next_mid: u32,
    fingerprint: String,
    cname: String,
    /// 设置本地描述后固定下来的 ICE 用户名片段与口令。
    ice: Option<(String, String)>,
    pub(super) media: Vec<Media>,
    data_mid: Option<u32>,
}

/// 安全随机字节；随机源不可用时返回 None。
fn random<const N: usize>() -> Option<[u8; N]> {
    let mut bytes = [0; N];
    moli_crypto::fill_secure_random(&mut bytes).ok()?;
    Some(bytes)
}

/// 指定长度的 Base64 字符串，ICE 凭据与 cname 使用同一字符集。
fn random_text<const N: usize>(length: usize) -> Option<String> {
    let mut text = base64::engine::general_purpose::STANDARD_NO_PAD.encode(random::<N>()?);
    text.truncate(length);
    Some(text)
}

impl Session {
    /// 创建会话；会话号为 63 位正整数，证书指纹在连接存续期间不变。随机源不可用时返回 None。
    pub(super) fn new() -> Option<Self> {
        let fingerprint = random::<32>()?.iter().map(|byte| format!("{byte:02X}")).collect::<Vec<_>>().join(":");
        Some(Self { id: u64::from_le_bytes(random()?) >> 1, version: 2, fingerprint, cname: random_text::<12>(16)?, ..Self::default() })
    }

    /// 登记一个收发器；`direction` 必须是已校验的枚举值。
    pub(super) fn add_media(&mut self, video: bool, direction: &str) -> Option<()> {
        let track = uuid::Builder::from_random_bytes(random()?).into_uuid().to_string();
        let ssrc = [u32::from_le_bytes(random()?), u32::from_le_bytes(random()?)];
        self.media.push(Media { video, direction: direction.to_owned(), mid: None, track, ssrc });
        Some(())
    }

    /// 生成一次 offer。未设置本地描述时每次更换 ICE 凭据并继续递增 mid，与 Chrome 相同。
    pub(super) fn offer(&mut self, data: bool) -> Option<String> {
        let (ufrag, password) = match &self.ice { Some(ice) => ice.clone(), None => (random_text::<3>(4)?, random_text::<18>(24)?) };
        let mut next_mid = self.next_mid;
        let mut take_mid = |mid: Option<u32>| mid.unwrap_or_else(|| { next_mid += 1; next_mid - 1 });
        let mids = self.media.iter().map(|media| take_mid(media.mid)).collect::<Vec<_>>();
        let data_mid = data.then(|| take_mid(self.data_mid));
        self.next_mid = next_mid;
        let bundle = mids.iter().chain(&data_mid).map(|mid| format!(" {mid}")).collect::<String>();
        let mut sdp = format!("v=0\r\no=- {} {} IN IP4 127.0.0.1\r\ns=-\r\nt=0 0\r\n", self.id, self.version);
        if !bundle.is_empty() { let _ = write!(sdp, "a=group:BUNDLE{bundle}\r\n"); }
        sdp.push_str("a=extmap-allow-mixed\r\na=msid-semantic: WMS\r\n");
        self.version += 1;
        let transport = |mid: u32| format!("a=ice-ufrag:{ufrag}\r\na=ice-pwd:{password}\r\na=ice-options:trickle\r\na=fingerprint:sha-256 {}\r\na=setup:actpass\r\na=mid:{mid}\r\n", self.fingerprint);
        let mut extensions = Vec::new();
        for (media, mid) in self.media.iter().zip(&mids) { media.write(&mut sdp, &transport(*mid), &self.cname, &mut extensions); }
        if let Some(mid) = data_mid {
            let _ = write!(sdp, "m=application 9 UDP/DTLS/SCTP webrtc-datachannel\r\nc=IN IP4 0.0.0.0\r\n{}a=sctp-port:5000\r\na=max-message-size:262144\r\n", transport(mid));
        }
        Some(sdp)
    }

    /// 应用本地描述：按媒体段顺序固定 mid 与 ICE 凭据，之后的 offer 复用它们。
    pub(super) fn apply_local(&mut self, sdp: &str) {
        let value = |section: &str, name: &str| section.lines().find_map(|line| line.strip_prefix(name)).map(str::to_owned);
        let mut media = self.media.iter_mut();
        for section in sdp.split("\r\nm=").skip(1) {
            let mid = value(section, "a=mid:").and_then(|mid| mid.parse().ok());
            if section.starts_with("application") { self.data_mid = mid; } else if let Some(media) = media.next() { media.mid = mid; }
        }
        if let (Some(ufrag), Some(password)) = (value(sdp, "a=ice-ufrag:"), value(sdp, "a=ice-pwd:")) { self.ice = Some((ufrag, password)); }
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

impl Media {
    fn sends(&self) -> bool { matches!(self.direction.as_str(), "sendrecv" | "sendonly") }

    /// 写出一个音频或视频段。
    fn write(&self, sdp: &mut String, transport: &str, cname: &str, extensions: &mut Vec<(u8, &'static str)>) {
        let mut video = String::new();
        let mut payloads = String::new();
        if self.video {
            let mut codecs = VIDEO_CODECS.iter().filter(|codec| !self.sends() || !codec.4).collect::<Vec<_>>();
            // 发送端能力表把 VP9 排在 H264 与 AV1 之后。
            if self.sends() { codecs.sort_by_key(|codec| match codec.2 { "VP8" => 0, "VP9" => 2, _ => 1 }); }
            for (payload, rtx, name, parameters, _) in codecs {
                let _ = write!(payloads, " {payload} {rtx}");
                let _ = write!(video, "a=rtpmap:{payload} {name}/90000\r\n");
                for feedback in ["goog-remb", "transport-cc", "ccm fir", "nack", "nack pli"] { let _ = write!(video, "a=rtcp-fb:{payload} {feedback}\r\n"); }
                if !parameters.is_empty() { let _ = write!(video, "a=fmtp:{payload} {parameters}\r\n"); }
                let _ = write!(video, "a=rtpmap:{rtx} rtx/90000\r\na=fmtp:{rtx} apt={payload}\r\n");
            }
            payloads.push_str(" 118 119 120");
            video.push_str("a=rtpmap:118 red/90000\r\na=rtpmap:119 rtx/90000\r\na=fmtp:119 apt=118\r\na=rtpmap:120 ulpfec/90000\r\n");
            if !self.sends() {
                payloads.push_str(" 49");
                video.push_str("a=rtpmap:49 flexfec-03/90000\r\na=rtcp-fb:49 goog-remb\r\na=rtcp-fb:49 transport-cc\r\na=fmtp:49 repair-window=10000000\r\n");
            }
        } else { payloads.push_str(" 111 63 9 0 8 13 110 126"); }
        let _ = write!(sdp, "m={} 9 UDP/TLS/RTP/SAVPF{payloads}\r\nc=IN IP4 0.0.0.0\r\na=rtcp:9 IN IP4 0.0.0.0\r\n{transport}", if self.video { "video" } else { "audio" });
        for (preferred, uri) in if self.video { VIDEO_EXTENSIONS } else { AUDIO_EXTENSIONS } { let _ = write!(sdp, "a=extmap:{} {uri}\r\n", extension_id(extensions, *preferred, uri)); }
        let _ = write!(sdp, "a={}\r\n", self.direction);
        if self.sends() { let _ = write!(sdp, "a=msid:- {}\r\n", self.track); }
        sdp.push_str("a=rtcp-mux\r\na=rtcp-rsize\r\na=rtcp-xr:rcvr-rtt=all\r\n");
        sdp.push_str(if self.video { &video } else { AUDIO_CODECS });
        if self.sends() {
            let sources = &self.ssrc[..if self.video { 2 } else { 1 }];
            if let [first, second] = sources { let _ = write!(sdp, "a=ssrc-group:FID {first} {second}\r\n"); }
            for source in sources { let _ = write!(sdp, "a=ssrc:{source} cname:{cname}\r\na=ssrc:{source} msid:- {}\r\n", self.track); }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 固定随机字段后返回 offer 的行。
    fn lines(session: &mut Session, data: bool) -> Vec<String> { session.offer(data).unwrap().lines().map(str::to_owned).collect() }

    #[test]
    fn data_only_offer_has_one_bundled_section() {
        let mut session = Session::new().unwrap();
        let offer = lines(&mut session, true);
        assert_eq!(offer[4], "a=group:BUNDLE 0");
        assert!(offer[1].ends_with(" 2 IN IP4 127.0.0.1"));
        assert_eq!(offer.last().unwrap(), "a=max-message-size:262144");
        assert_eq!(offer.len(), 17);
        assert_eq!(lines(&mut Session::new().unwrap(), false).len(), 6);
    }

    /// 未提交时 mid 继续递增；提交本地描述后 mid 与 ICE 凭据固定。
    #[test]
    fn local_description_freezes_mid_and_ice() {
        let mut session = Session::new().unwrap();
        let first = session.offer(true).unwrap();
        assert!(session.offer(true).unwrap().contains("a=group:BUNDLE 1\r\n"));
        session.apply_local(&first);
        let after = session.offer(true).unwrap();
        assert_eq!(after.lines().skip(2).collect::<Vec<_>>(), first.lines().skip(2).collect::<Vec<_>>());
        assert!(after.lines().nth(1).unwrap().contains(" 4 IN IP4 "));
    }

    /// 音频在前时视频扩展头改号，单独的视频段使用默认编号；收发与只收的编码表不同。
    #[test]
    fn media_sections_follow_chrome_tables() {
        let mut session = Session::new().unwrap();
        session.add_media(false, "sendrecv").unwrap();
        session.add_media(true, "sendrecv").unwrap();
        let offer = session.offer(false).unwrap();
        assert!(offer.contains("m=video 9 UDP/TLS/RTP/SAVPF 96 97 102 103 104 107 108 109 114 115 116 117 39 40 45 46 98 99 100 101 118 119 120\r\n"));
        assert!(offer.contains("a=extmap:14 urn:ietf:params:rtp-hdrext:toffset\r\n") && offer.contains("a=extmap:13 urn:3gpp:video-orientation\r\n"));
        let mut session = Session::new().unwrap();
        session.add_media(true, "recvonly").unwrap();
        let offer = session.offer(true).unwrap();
        assert!(offer.contains("SAVPF 96 97 98 99 100 101 35 36 37 38 102 103 104 107 108 109 114 115 116 117 39 40 41 42 43 44 45 46 47 48 118 119 120 49\r\n"));
        assert!(offer.contains("a=extmap:9 urn:ietf:params:rtp-hdrext:sdes:mid\r\n") && !offer.contains("a=ssrc:"));
        assert!(offer.find("m=video").unwrap() < offer.find("m=application").unwrap());
    }
}
