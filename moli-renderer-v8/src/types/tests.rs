#[cfg(test)]
mod tests {
    use super::{ImageRequestCorsMode, ImageRequestKey, PendingSubresourceContinuation};

    #[test]
    fn image_request_identity_canonicalizes_cross_origin_state() {
        assert_eq!(
            ImageRequestCorsMode::from_cross_origin_attribute(None),
            ImageRequestCorsMode::NoCors
        );
        assert_eq!(
            ImageRequestCorsMode::from_cross_origin_attribute(Some("invalid")),
            ImageRequestCorsMode::Anonymous
        );
        assert_eq!(
            ImageRequestCorsMode::from_cross_origin_attribute(Some(" USE-CREDENTIALS ")),
            ImageRequestCorsMode::UseCredentials
        );

        let url = "https://example.test/image.png".to_owned();
        assert_ne!(
            ImageRequestKey::with_density(url.clone(), ImageRequestCorsMode::NoCors, 1.0),
            ImageRequestKey::with_density(url.clone(), ImageRequestCorsMode::Anonymous, 1.0),
            "cache and in-flight identity must include the canonical CORS mode"
        );
        assert_ne!(
            ImageRequestKey::with_density(url.clone(), ImageRequestCorsMode::NoCors, 1.0),
            ImageRequestKey::with_density(url, ImageRequestCorsMode::NoCors, 2.0),
            "responsive-image identity must include the selected candidate density"
        );

        let infinite_density = ImageRequestKey::with_density(
            "https://example.test/zero-source-size.png".to_owned(),
            ImageRequestCorsMode::NoCors,
            f64::INFINITY,
        );
        assert!(infinite_density.density().is_infinite());
    }

    #[test]
    fn element_resource_continuations_identify_document_load_event_delays() {
        let image = PendingSubresourceContinuation::Image {
            image_handle: crate::document_runtime::DomHandle::new(1),
            sequence: crate::native_bridge::ImageLoadEventId::new(1),
            request_initiator_type: crate::types::SubresourceRequestInitiatorType::Parser,
        };
        let media = PendingSubresourceContinuation::Media {
            media_handle: crate::document_runtime::DomHandle::new(2),
            sequence: crate::native_bridge::MediaLoadSequenceId::new(2),
        };
        let text_track = PendingSubresourceContinuation::TextTrack {
            track_handle: crate::document_runtime::DomHandle::new(3),
            sequence: crate::native_bridge::TextTrackLoadSequenceId::new(3),
        };
        let stylesheet_subresource = PendingSubresourceContinuation::StylesheetSubresource {
            binding: crate::frame_owner_model::StylesheetSubresourceLoadDelayBinding::Main {
                owner: crate::frame_owner_model::FrameDocumentTaskOwner::new(
                    crate::frame_owner_model::FrameSchedulerLaneId(4),
                    crate::frame_owner_model::LocalWindowId(4),
                    crate::frame_owner_model::DocumentId(4),
                ),
                load_delay_token: None,
            },
            web_font: None,
            css_image: None,
        };

        assert!(image.delays_document_load_event());
        assert_eq!(
            image.request_initiator_type(),
            crate::types::SubresourceRequestInitiatorType::Parser
        );
        assert_eq!(
            media.request_initiator_type(),
            crate::types::SubresourceRequestInitiatorType::Other
        );
        assert_eq!(
            stylesheet_subresource.request_initiator_type(),
            crate::types::SubresourceRequestInitiatorType::Css
        );
        assert!(media.delays_document_load_event());
        assert!(text_track.delays_document_load_event());
        assert!(stylesheet_subresource.delays_document_load_event());
        assert!(!PendingSubresourceContinuation::Beacon.delays_document_load_event());
    }
}
