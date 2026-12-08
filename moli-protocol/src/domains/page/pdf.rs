use crate::automation::DevToolsPrintToPdfCommand;

pub(super) use moli_paint::raster_pdf::{RasterPdfOptions, build_raster_pdf};

/// 将协议打印参数传入共享编码器，保证 CLI 和 CDP 使用同一校验与错误文本。
///
/// 参数：command 为已解析的协议命令；返回：已验证配置。
/// 错误：尺寸、缩放、页码非法时返回共享 PdfError；注意：不改变参数默认值。
pub(super) fn from_command(command: &DevToolsPrintToPdfCommand) -> Result<RasterPdfOptions, moli_paint::raster_pdf::PdfError> {
    RasterPdfOptions::from_print_parameters(command.scale, [command.margin_left, command.margin_right, command.margin_top, command.margin_bottom], [command.paper_width, command.paper_height], command.landscape.unwrap_or(false), command.page_ranges.as_deref().unwrap_or(""))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::automation::{AutomationContext, DevToolsPrintToPdfTransferMode, FrontendProtocol};

    fn command() -> DevToolsPrintToPdfCommand {
        DevToolsPrintToPdfCommand {
            context: AutomationContext {
                protocol: FrontendProtocol::Cdp,
                session_id: None,
                target_id: None,
                browser_context_id: None,
            },
            landscape: None,
            print_background: None,
            scale: None,
            paper_width: None,
            paper_height: None,
            margin_top: None,
            margin_bottom: None,
            margin_left: None,
            margin_right: None,
            page_ranges: None,
            shrink_to_fit: None,
            transfer_mode: Some(DevToolsPrintToPdfTransferMode::ReturnAsBase64),
        }
    }

    #[test]
    fn writes_cross_referenced_paginated_pdf() {
        let mut command = command();
        command.paper_width = Some(4.0);
        command.paper_height = Some(4.0);
        command.margin_top = Some(0.0);
        command.margin_bottom = Some(0.0);
        command.margin_left = Some(0.0);
        command.margin_right = Some(0.0);
        let options = from_command(&command).unwrap();
        let pdf = build_raster_pdf(&[0xff, 0xd8, 0xff, 0xd9], 400, 900, &options).unwrap();
        let text = String::from_utf8_lossy(&pdf);

        assert!(pdf.starts_with(b"%PDF-1.7"));
        assert!(pdf.ends_with(b"%%EOF\n"));
        assert!(text.contains("/Count 3"));
        assert_eq!(text.matches("/Type /Page ").count(), 3);
        assert_eq!(text.matches("/Subtype /Image").count(), 1);

        let xref_offset = text
            .rsplit_once("startxref\n")
            .and_then(|(_, tail)| tail.lines().next())
            .unwrap()
            .parse::<usize>()
            .unwrap();
        assert_eq!(&pdf[xref_offset..xref_offset + 4], b"xref");
    }

    #[test]
    fn landscape_swaps_media_box_and_ranges_are_normalized() {
        let mut command = command();
        command.landscape = Some(true);
        command.paper_width = Some(8.0);
        command.paper_height = Some(10.0);
        command.margin_top = Some(0.0);
        command.margin_bottom = Some(0.0);
        command.margin_left = Some(0.0);
        command.margin_right = Some(0.0);
        command.page_ranges = Some("3, 1-2,2".to_owned());
        let options = from_command(&command).unwrap();
        let pdf = build_raster_pdf(&[0xff, 0xd8, 0xff, 0xd9], 800, 2400, &options).unwrap();
        let text = String::from_utf8_lossy(&pdf);

        assert!(text.contains("/MediaBox [0 0 720 576]"));
        assert!(text.contains("/Count 3"));
    }

    #[test]
    fn validates_chromium_scale_and_page_range_errors() {
        let mut invalid_scale = command();
        invalid_scale.scale = Some(2.01);
        let error = from_command(&invalid_scale).unwrap_err();
        assert_eq!(error.code(), -32602);
        assert_eq!(error.message(), "scale is outside of [0.1 - 2] range");

        let mut invalid_range = command();
        invalid_range.page_ranges = Some("4-2".to_owned());
        let error = from_command(&invalid_range).unwrap_err();
        assert_eq!(error.code(), -32000);
        assert_eq!(error.message(), "Page range is invalid (start > end)");

        let mut syntax_error = command();
        syntax_error.page_ranges = Some("1-a".to_owned());
        let error = from_command(&syntax_error).unwrap_err();
        assert_eq!(error.message(), "Page range syntax error");
    }

    #[test]
    fn rejects_ranges_wholly_beyond_document() {
        let mut command = command();
        command.page_ranges = Some("998-999".to_owned());
        command.margin_top = Some(0.0);
        command.margin_bottom = Some(0.0);
        command.margin_left = Some(0.0);
        command.margin_right = Some(0.0);
        let options = from_command(&command).unwrap();
        let error = build_raster_pdf(&[0xff, 0xd8, 0xff, 0xd9], 800, 600, &options).unwrap_err();
        assert_eq!(error.message(), "Page range exceeds page count");
    }
}
