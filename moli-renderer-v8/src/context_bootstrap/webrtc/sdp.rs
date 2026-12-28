//! SDP 文本的解析与校验；报错文字取自 Chrome 156。

/// 一个 `m=` 段。
#[derive(Clone, Debug)]
pub(super) struct Section {
    pub(super) kind: String,
    pub(super) port: u32,
    pub(super) payloads: Vec<String>,
    /// `m=` 之后的各行，不含换行。
    pub(super) lines: Vec<String>,
}

/// 解析后的会话描述。
#[derive(Clone, Debug, Default)]
pub(super) struct Description {
    /// 第一个 `m=` 之前的各行。
    pub(super) session: Vec<String>,
    pub(super) sections: Vec<Section>,
}

fn attribute<'a>(lines: &'a [String], name: &str) -> Option<&'a str> {
    lines.iter().find_map(|line| line.strip_prefix("a=")?.strip_prefix(name)?.strip_prefix(':'))
}

impl Section {
    /// 属性 `a=name:value` 的值。
    pub(super) fn attribute(&self, name: &str) -> Option<&str> { attribute(&self.lines, name) }

    /// 段标识；对端没有写 `a=mid` 时用段序号代替。
    pub(super) fn mid(&self, index: usize) -> String { self.attribute("mid").map_or_else(|| index.to_string(), str::to_owned) }

    /// 收发方向；缺省为 `sendrecv`。
    pub(super) fn direction(&self) -> &'static str {
        ["sendonly", "recvonly", "inactive"].into_iter().find(|name| self.lines.iter().any(|line| line.strip_prefix("a=") == Some(name))).unwrap_or("sendrecv")
    }

    /// 是否为数据通道段。
    pub(super) fn is_data(&self) -> bool { self.kind == "application" }
}

impl Description {
    /// 段内属性，缺省时取会话级的同名属性。
    pub(super) fn inherited<'a>(&'a self, section: &'a Section, name: &str) -> Option<&'a str> { section.attribute(name).or_else(|| attribute(&self.session, name)) }

    /// 第一个有效段的 ICE 用户名片段与口令。
    pub(super) fn credentials(&self) -> Option<(String, String)> {
        let section = self.sections.iter().find(|section| section.port != 0)?;
        Some((self.inherited(section, "ice-ufrag")?.to_owned(), self.inherited(section, "ice-pwd")?.to_owned()))
    }

    /// 全部 ICE 候选的正文。
    pub(super) fn candidates(&self) -> impl Iterator<Item = &str> { self.sections.iter().flat_map(|section| &section.lines).filter_map(|line| line.strip_prefix("a=candidate:")) }

    /// 对端允许的最大消息字节数；没有数据段时为 `None`，未声明时为标准默认值 65536，0 表示不限。
    pub(super) fn max_message_size(&self) -> Option<f64> {
        let section = self.sections.iter().find(|section| section.is_data())?;
        let size = section.attribute("max-message-size").and_then(|size| size.trim().parse::<f64>().ok()).unwrap_or(65_536.0);
        Some(if size == 0.0 { f64::INFINITY } else { size })
    }

    /// 应用描述前必须具备的安全字段；缺少时返回错误正文。
    pub(super) fn security_error(&self) -> Option<&'static str> {
        let active = || self.sections.iter().filter(|section| section.port != 0);
        if active().any(|section| self.inherited(section, "fingerprint").is_none()) { return Some("Called with SDP without DTLS fingerprint."); }
        active().any(|section| self.inherited(section, "ice-ufrag").is_none() || self.inherited(section, "ice-pwd").is_none()).then_some("Called with SDP without ice-ufrag and ice-pwd.")
    }
}

/// 解析 SDP；失败时返回完整的 `Failed to parse SessionDescription. …` 正文。
pub(super) fn parse(text: &str) -> Result<Description, String> {
    let fail = |line: &str, reason: &str| Err(format!("Failed to parse SessionDescription. {line} {reason}"));
    let mut lines = Vec::new();
    let mut rest = text;
    while !rest.is_empty() {
        let Some((line, tail)) = rest.split_once('\n') else {
            // 最后一行必须以换行结束；前四行缺失时先报缺行。
            if lines.len() >= 4 { return fail(rest, "Invalid SDP line."); }
            lines.push(rest);
            break;
        };
        lines.push(line.strip_suffix('\r').unwrap_or(line));
        rest = tail;
    }
    let mut position = 0;
    for required in ["v=", "o=", "s=", "t="] {
        // `s=` 与 `t=` 之间允许出现可选行。
        while required == "t=" && lines.get(position).is_some_and(|line| ["i=", "u=", "e=", "p=", "c=", "b="].iter().any(|prefix| line.starts_with(prefix))) { position += 1; }
        let line = lines.get(position).copied().unwrap_or_default();
        if !line.starts_with(required) { return fail(line, &format!("Expect line: {required}")); }
        if required == "o=" && line.split(' ').count() != 6 { return fail(line, "Expects 6 fields."); }
        position += 1;
    }
    let mut description = Description { session: lines[..position].iter().map(|line| (*line).to_owned()).collect(), sections: Vec::new() };
    for line in lines[position..].iter().copied() {
        let bytes = line.as_bytes();
        if bytes.len() < 2 || bytes[1] != b'=' || !bytes[0].is_ascii_lowercase() { return fail(line, "Invalid SDP line."); }
        if let Some(fingerprint) = line.strip_prefix("a=fingerprint:") {
            let digest = fingerprint.split_once(' ').map_or("", |(_, digest)| digest);
            if digest.len() < 2 || digest.split(':').any(|pair| pair.len() != 2 || u8::from_str_radix(pair, 16).is_err()) { return fail(line, "Failed to create fingerprint from the digest."); }
        }
        if let Some(media) = line.strip_prefix("m=") {
            let fields = media.split(' ').collect::<Vec<_>>();
            if fields.len() < 4 { return fail(line, "Expects at least 4 fields."); }
            let Some(port) = fields[1].split('/').next().and_then(|port| port.parse().ok()) else { return fail(line, "The port number is invalid"); };
            description.sections.push(Section { kind: fields[0].to_owned(), port, payloads: fields[3..].iter().map(|value| (*value).to_owned()).collect(), lines: Vec::new() });
        } else {
            let target = description.sections.last_mut().map_or(&mut description.session, |section| &mut section.lines);
            target.push(line.to_owned());
        }
    }
    Ok(description)
}

/// 在指定段插入一行 ICE 候选，位置与 Chrome 相同：媒体段在 `a=rtcp:` 之后，数据段在 `c=` 之后。
pub(super) fn with_candidate(text: &str, index: usize, candidate: &str) -> String {
    let mut output = String::with_capacity(text.len() + candidate.len() + 4);
    let (mut section, mut anchor) = (None, None);
    let lines = text.split_inclusive('\n').collect::<Vec<_>>();
    for (position, line) in lines.iter().enumerate() {
        if line.starts_with("m=") { section = Some(section.map_or(0, |current| current + 1)); }
        if section == Some(index) && ["c=", "a=rtcp:", "a=candidate:"].iter().any(|prefix| line.starts_with(prefix)) { anchor = Some(position); }
    }
    for (position, line) in lines.iter().enumerate() {
        output.push_str(line);
        if anchor == Some(position) { output.push_str("a="); output.push_str(candidate); output.push_str("\r\n"); }
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEAD: &str = "v=0\r\no=- 1 2 IN IP4 127.0.0.1\r\ns=-\r\nt=0 0\r\n";

    /// 每条正文取自 Chrome 156。
    #[test]
    fn parse_errors_match_chrome() {
        let error = |text: &str| parse(text).err().unwrap_or_default();
        assert_eq!(error(""), "Failed to parse SessionDescription.  Expect line: v=");
        assert_eq!(error("abc"), "Failed to parse SessionDescription. abc Expect line: v=");
        assert_eq!(error("v=0\r\n"), "Failed to parse SessionDescription.  Expect line: o=");
        assert_eq!(error("v=0\r\no=zz\r\ns=-\r\nt=0 0\r\n"), "Failed to parse SessionDescription. o=zz Expects 6 fields.");
        assert_eq!(error("v=0\r\no=- 1 2 IN IP4 127.0.0.1\r\n"), "Failed to parse SessionDescription.  Expect line: s=");
        assert_eq!(error("v=0\r\no=- 1 2 IN IP4 127.0.0.1\r\ns=-\r\n"), "Failed to parse SessionDescription.  Expect line: t=");
        assert_eq!(error(&format!("{HEAD}zzz\r\n")), "Failed to parse SessionDescription. zzz Invalid SDP line.");
        assert_eq!(error(&format!("{HEAD}a=x:1")), "Failed to parse SessionDescription. a=x:1 Invalid SDP line.");
        assert_eq!(error(&format!("{HEAD}a=fingerprint:sha-256 zz\r\n")), "Failed to parse SessionDescription. a=fingerprint:sha-256 zz Failed to create fingerprint from the digest.");
        assert!(parse(HEAD).unwrap().sections.is_empty());
        assert!(parse(&HEAD.replace("\r\n", "\n")).is_ok());
    }

    #[test]
    fn candidate_goes_after_the_connection_lines() {
        let text = format!("{HEAD}m=audio 9 UDP/TLS/RTP/SAVPF 0\r\nc=IN IP4 0.0.0.0\r\na=rtcp:9 IN IP4 0.0.0.0\r\na=mid:0\r\nm=application 9 UDP/DTLS/SCTP webrtc-datachannel\r\nc=IN IP4 0.0.0.0\r\na=mid:1\r\n");
        assert!(with_candidate(&text, 0, "candidate:1").contains("a=rtcp:9 IN IP4 0.0.0.0\r\na=candidate:1\r\na=mid:0"));
        let text = with_candidate(&text, 1, "candidate:2");
        assert!(text.contains("c=IN IP4 0.0.0.0\r\na=candidate:2\r\na=mid:1"));
        assert_eq!(parse(&text).unwrap().candidates().collect::<Vec<_>>(), ["2"]);
    }
}
