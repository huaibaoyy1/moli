use super::{
    CdpConnection, CdpSessionRoute, TargetPageProtocolAttachmentIdentity,
    TargetPageResidenceIdentity,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct CommandOwnerScope {
    identity: CommandOwnerIdentity,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum CommandOwnerIdentity {
    Session(String),
    Route(CdpSessionRoute),
    Navigation {
        initiator: Box<CommandOwnerScope>,
        target_route: CdpSessionRoute,
    },
}

impl CommandOwnerScope {
    pub(crate) fn capture(conn: &CdpConnection, session_id: Option<&str>) -> Self {
        match session_id {
            Some(session_id) => Self::for_session(session_id),
            None => Self::for_route(Self::capture_default_route(conn)),
        }
    }

    fn capture_default_route(conn: &CdpConnection) -> CdpSessionRoute {
        let Some(browser_context) = conn.browser_context.as_ref() else {
            return CdpSessionRoute::Browser;
        };
        match browser_context.active_target_id_owned() {
            Some(target_id) => CdpSessionRoute::PageTarget {
                browser_context_id: browser_context.id.clone(),
                target_id,
                session_key: moli_page_types::DevToolsSessionKey::Primary,
            },
            None => CdpSessionRoute::BrowserContext {
                browser_context_id: browser_context.id.clone(),
            },
        }
    }

    pub(crate) fn for_session(session_id: &str) -> Self {
        Self {
            identity: CommandOwnerIdentity::Session(session_id.to_owned()),
        }
    }

    pub(crate) fn for_route(route: CdpSessionRoute) -> Self {
        Self {
            identity: CommandOwnerIdentity::Route(route),
        }
    }

    pub(crate) fn for_page_attachment(attachment: &TargetPageProtocolAttachmentIdentity) -> Self {
        if let Some(session_id) = attachment.session_id() {
            return Self::for_session(session_id);
        }
        Self::for_page_residence(attachment.page_owner())
    }

    pub(crate) fn for_page_residence(page: &TargetPageResidenceIdentity) -> Self {
        let route = match page.target_id() {
            Some(target_id) => CdpSessionRoute::PageTarget {
                browser_context_id: page.browser_context_id().to_owned(),
                target_id: target_id.to_owned(),
                session_key: moli_page_types::DevToolsSessionKey::Primary,
            },
            None => CdpSessionRoute::BrowserContext {
                browser_context_id: page.browser_context_id().to_owned(),
            },
        };
        Self::for_route(route)
    }

    /// 将已获准导航绑定到精确目标；参数为当前连接，返回目标所有者，无存活目标时返回 None。
    /// 原会话仅保留设置和回包归属；断开后不得让事务跟随其他活动目标。
    pub(crate) fn for_navigation_target(&self, conn: &CdpConnection) -> Option<Self> {
        let (browser_context_id, target_id) = conn.target_owner_identity_for_owner(self)?;
        if matches!(&self.identity, CommandOwnerIdentity::Navigation { .. }) {
            return Some(self.clone());
        }
        let target_id = target_id.or_else(|| conn.browser_context_by_id(&browser_context_id)?.active_target_id_owned())?;
        Some(Self {
            identity: CommandOwnerIdentity::Navigation {
                initiator: Box::new(self.clone()),
                target_route: CdpSessionRoute::PageTarget {
                    browser_context_id,
                    target_id,
                    session_key: moli_page_types::DevToolsSessionKey::Primary,
                },
            },
        })
    }

    pub(crate) fn session_id(&self) -> Option<&str> {
        match &self.identity {
            CommandOwnerIdentity::Session(session_id) => Some(session_id),
            CommandOwnerIdentity::Route(_) => None,
            CommandOwnerIdentity::Navigation { initiator, .. } => initiator.session_id(),
        }
    }

    /// 从连接解析当前权限路由，失效的普通会话返回 None；调用方仍须校验目标和导航代际。
    /// 导航只在原会话仍属于冻结目标时读取其设置，撤销后由该精确目标继续持有事务。
    pub(crate) fn resolve_route(&self, conn: &CdpConnection) -> Option<CdpSessionRoute> {
        match &self.identity {
            CommandOwnerIdentity::Session(session_id) => conn.session_route(Some(session_id)),
            CommandOwnerIdentity::Route(route) => Some(route.clone()),
            CommandOwnerIdentity::Navigation { initiator, target_route } => Some(
                initiator.resolve_route(conn)
                    .filter(|route| route.addresses_same_target_as(target_route))
                    .unwrap_or_else(|| target_route.clone()),
            ),
        }
    }

    pub(crate) fn explicit_route(&self) -> Option<&CdpSessionRoute> {
        match &self.identity {
            CommandOwnerIdentity::Session(_) => None,
            CommandOwnerIdentity::Route(route) => Some(route),
            CommandOwnerIdentity::Navigation { target_route, .. } => Some(target_route),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::automation::{
        AutomationContext, DevToolsSessionId, DevToolsTargetId, FrontendProtocol,
    };
    use crate::conn::{BrowserContext, PageTargetHost};

    fn page_context(session_id: &str, target_id: &str) -> AutomationContext {
        AutomationContext {
            protocol: FrontendProtocol::Cdp,
            session_id: Some(DevToolsSessionId::from(session_id)),
            target_id: Some(DevToolsTargetId::from(target_id)),
            browser_context_id: None,
        }
    }

    #[test]
    fn root_page_scope_freezes_the_concrete_active_target() {
        let mut conn = CdpConnection::default();
        let mut browser_context = BrowserContext::new("BID-scope".to_owned());
        browser_context.set_active_target_id("TID-original");
        conn.install_browser_context_fixture_for_test(browser_context);

        let scope = CommandOwnerScope::capture(&conn, None);
        conn.browser_context
            .as_mut()
            .expect("browser context")
            .set_active_target_id("TID-replacement");

        assert_eq!(
            conn.target_owner_identity_for_owner(&scope,),
            Some(("BID-scope".to_owned(), Some("TID-original".to_owned())))
        );
    }

    #[test]
    fn root_scope_without_a_browser_context_has_explicit_browser_authority() {
        let conn = CdpConnection::default();

        let scope = CommandOwnerScope::capture(&conn, None);

        assert_eq!(scope.explicit_route(), Some(&CdpSessionRoute::Browser));
    }

    #[test]
    fn root_scope_without_a_page_has_explicit_browser_context_authority() {
        let mut conn = CdpConnection::default();
        conn.browser_context = Some(BrowserContext::new("BID-empty".to_owned()));

        let scope = CommandOwnerScope::capture(&conn, None);

        assert_eq!(
            scope.explicit_route(),
            Some(&CdpSessionRoute::BrowserContext {
                browser_context_id: "BID-empty".to_owned(),
            })
        );
    }

    #[test]
    fn explicit_target_preserves_matching_attached_session_authority() {
        let mut conn = CdpConnection::default();
        let mut browser_context = BrowserContext::new_with_page_for_test("BID-owner", "TID-owner");
        browser_context.attach_active_session("SID-primary");
        assert!(
            browser_context
                .assign_attached_session_to_target("TID-owner", "SID-attached".to_owned(),)
        );
        conn.install_browser_context_fixture_for_test(browser_context);

        let owner = conn
            .command_owner_scope_for_devtools_context(&page_context("SID-attached", "TID-owner"))
            .expect("matching attached attachment should own the command");

        assert_eq!(owner.session_id(), Some("SID-attached"));
        assert!(owner.explicit_route().is_none());
    }

    #[test]
    fn explicit_target_routes_protocol_neutral_session_and_rejects_wrong_cdp_attachment() {
        let mut conn = CdpConnection::default();
        let mut browser_context =
            BrowserContext::new_with_page_for_test("BID-owner", "TID-primary");
        browser_context.attach_active_session("SID-primary");
        assert!(
            browser_context.insert_page_target_host(PageTargetHost::with_url(
                "TID-background".to_owned(),
                Some("SID-background".to_owned()),
                "about:blank".to_owned(),
            ))
        );
        conn.install_browser_context_fixture_for_test(browser_context);

        let protocol_neutral = conn
            .command_owner_scope_for_devtools_context(&page_context(
                "webdriver-session",
                "TID-background",
            ))
            .expect("non-CDP session should use its explicit target");
        assert_eq!(protocol_neutral.session_id(), None);
        assert_eq!(
            protocol_neutral.explicit_route(),
            Some(&CdpSessionRoute::PageTarget {
                browser_context_id: "BID-owner".to_owned(),
                target_id: "TID-background".to_owned(),
                session_key: moli_page_types::DevToolsSessionKey::Primary,
            })
        );

        assert!(
            conn.command_owner_scope_for_devtools_context(&page_context(
                "SID-primary",
                "TID-background",
            ))
            .is_none(),
            "a real CDP attachment cannot address another target",
        );
    }

    /// 构造两个页面与一个独立调试附加；返回连接，无外部 IO，失败仅表示 fixture 不合法。
    fn navigation_context() -> CdpConnection {
        let mut conn = CdpConnection::default();
        let mut context = BrowserContext::new_with_page_for_test("BID-navigation", "TID-original");
        context.attach_active_session("SID-primary");
        assert!(context.assign_attached_session_to_target("TID-original", "SID-navigation".to_owned()));
        assert!(context.insert_page_target_host(PageTargetHost::empty("TID-other".to_owned())));
        conn.install_browser_context_fixture_for_test(context);
        conn
    }

    /// 无参数；验证断连保留导航目标而普通命令失效，返回空，合同不符时断言失败。
    #[test]
    fn navigation_keeps_target_after_detach_without_reviving_command_authority() {
        let mut conn = navigation_context();
        let command = CommandOwnerScope::for_session("SID-navigation");
        let navigation = command.for_navigation_target(&conn).expect("admitted navigation");
        assert_eq!(navigation.resolve_route(&conn), command.resolve_route(&conn));
        assert!(matches!(navigation.resolve_route(&conn), Some(CdpSessionRoute::PageTarget { session_key: moli_page_types::DevToolsSessionKey::Attached(_), .. })));
        conn.rollback_attached_session_without_event("SID-navigation");
        conn.browser_context.as_mut().expect("context").set_active_target_id("TID-other");
        assert_eq!(command.resolve_route(&conn), None);
        assert_eq!(navigation.session_id(), Some("SID-navigation"));
        assert_eq!(navigation.resolve_route(&conn), Some(CdpSessionRoute::PageTarget {
            browser_context_id: "BID-navigation".to_owned(), target_id: "TID-original".to_owned(), session_key: moli_page_types::DevToolsSessionKey::Primary,
        }));
        assert_eq!(conn.target_owner_identity_for_owner(&navigation), Some(("BID-navigation".to_owned(), Some("TID-original".to_owned()))));
        conn.browser_context.as_mut().expect("context").take_page_target_for_close("TID-original").expect("target removed");
        assert_eq!(conn.target_owner_identity_for_owner(&navigation), None);
    }

    /// 无参数；验证会话改绑不会借用另一个页面的设置，返回空，路由漂移时断言失败。
    #[test]
    fn navigation_never_uses_rebound_session_settings_from_another_target() {
        let mut conn = navigation_context();
        let command = CommandOwnerScope::for_session("SID-navigation");
        let navigation = command.for_navigation_target(&conn).expect("admitted navigation");
        conn.rollback_attached_session_without_event("SID-navigation");
        conn.target_control.commit_attached_session("SID-navigation".to_owned(), None, "TID-other", CdpSessionRoute::PageTarget {
            browser_context_id: "BID-navigation".to_owned(), target_id: "TID-other".to_owned(), session_key: moli_page_types::DevToolsSessionKey::Primary,
        }, false, false);
        assert_ne!(navigation.resolve_route(&conn), command.resolve_route(&conn));
        assert_eq!(conn.target_owner_identity_for_owner(&navigation), Some(("BID-navigation".to_owned(), Some("TID-original".to_owned()))));
    }

    /// 无参数；验证失效会话不可取得导航权限，返回空，越权时断言失败。
    #[test]
    fn missing_session_cannot_acquire_navigation_target_authority() {
        let conn = navigation_context();
        assert!(CommandOwnerScope::for_session("SID-missing").for_navigation_target(&conn).is_none());
    }

    /// 无参数；验证断连不放松替换及关闭校验，返回空，接受旧 token 时断言失败。
    #[test]
    fn detached_navigation_still_rejects_superseded_and_closed_target_tokens() {
        let mut conn = navigation_context();
        let navigation = CommandOwnerScope::for_session("SID-navigation").for_navigation_target(&conn).expect("navigation");
        let first = conn.start_document_navigation_for_owner(&navigation, "LOADER-first".to_owned()).expect("first token");
        conn.rollback_attached_session_without_event("SID-navigation");
        assert!(conn.accepts_pending_document_navigation_for_owner(&navigation, &first));
        let next = conn.start_document_navigation_for_owner(&navigation, "LOADER-next".to_owned()).expect("next token");
        assert!(!conn.accepts_pending_document_navigation_for_owner(&navigation, &first));
        assert!(conn.accepts_pending_document_navigation_for_owner(&navigation, &next));
        conn.browser_context.as_mut().expect("context").take_page_target_for_close("TID-original").expect("target removed");
        assert!(!conn.accepts_pending_document_navigation_for_owner(&navigation, &next));
        assert!(navigation.for_navigation_target(&conn).is_none());
    }
}
