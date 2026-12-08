use super::*;
use super::form_controls::*;
use super::form_methods::*;
use super::event_handlers::{
    install_global_event_handler_template_bindings as install_global_event_handler_templates_for_owner,
    install_svg_element_event_handler_template_bindings,
    install_svg_element_final_event_handler_template_bindings as install_svg_element_final_event_handlers,
    install_svg_element_late_event_handler_template_bindings as install_svg_element_late_event_handlers,
    GlobalEventHandlerOwner,
};
use super::ordered_forms;

pub(crate) fn install_global_event_handler_template_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
    interface_name: &str,
) {
    let owner = match interface_name {
        "Document" => GlobalEventHandlerOwner::Document,
        "SVGElement" => {
            install_svg_element_event_handler_template_bindings(scope, template);
            return;
        }
        _ => return,
    };
    install_global_event_handler_templates_for_owner(scope, template, owner);
}

pub(crate) fn install_document_event_handler_template_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
) {
    super::event_handlers::install_document_event_handler_template_bindings(scope, template);
}

pub(crate) fn install_svg_element_late_event_handler_template_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
) {
    install_svg_element_late_event_handlers(scope, template);
}

pub(crate) fn install_svg_element_trailing_global_attributes<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
) {
    let prototype = template.prototype_template(scope);
    SvgElementTrailingGlobalAttributesPrototypeDeclaration::initialize_prototype_template(
        scope, prototype,
    );
}

pub(crate) fn install_svg_element_final_event_handler_template_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
) {
    install_svg_element_final_event_handlers(scope, template);
}

pub(crate) fn install_element_template_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
    interface_name: &str,
) {
    let prototype = template.prototype_template(scope);
    macro_rules! install {
        ($($declaration:ident),+ $(,)?) => {{
            $($declaration::initialize_prototype_template(scope, prototype);)+
        }};
    }

    match interface_name {
        "Element" => install!(ElementCompositePrototypeDeclaration),
        "Document" => install!(DocumentCustomElementRegistryPrototypeDeclaration),
        "HTMLElement" => install!(HtmlElementCompositePrototypeDeclaration),
        "SVGElement" => install!(
            SvgElementGlobalAttributesPrototypeDeclaration,
            ElementStylePrototypeDeclaration,
        ),
        "MathMLElement" => install!(
            MathMLElementCompositePrototypeDeclaration,
            MathMLElementExtraEventHandlersPrototypeDeclaration,
        ),
        _ => {}
    }

    if let Some(interface) = HTML_ALIGN_REFLECTION_INTERFACES
        .iter()
        .copied()
        .find(|interface| interface.name() == interface_name)
    {
        install_html_align_template_binding(scope, prototype, interface);
    }
    if HTML_COMPACT_REFLECTION_INTERFACES.contains(&interface_name) {
        install!(HtmlCompactPrototypeDeclaration);
    }
    if interface_name != "HTMLButtonElement"
        && interface_name != "HTMLAnchorElement"
        && let Some(interface) = HTML_NAME_REFLECTION_INTERFACES
            .iter()
            .copied()
            .find(|interface| interface.name() == interface_name)
    {
        install_html_name_template_binding(scope, prototype, interface);
    }


    


    match interface_name {
        "HTMLLIElement" => install!(HtmlLiElementValuePrototypeDeclaration),
        "HTMLOListElement" => install!(HtmlOListElementCompositePrototypeDeclaration),
        "HTMLUListElement" => install!(HtmlUListElementPrototypeDeclaration),
        "HTMLBodyElement" => install!(HtmlBodyElementCompositePrototypeDeclaration),
        "HTMLFrameSetElement" => {
            install!(HtmlFrameSetElementCompositePrototypeDeclaration);
        }
        "HTMLHRElement" => install!(HtmlHrElementCompositePrototypeDeclaration),
        "HTMLFontElement" => install!(HtmlFontElementLegacyPrototypeDeclaration),
        "HTMLMarqueeElement" => install!(HtmlMarqueeElementCompositePrototypeDeclaration),
        "HTMLScriptElement" => install!(HtmlScriptElementPrototypeDeclaration),
        "SVGScriptElement" => install!(SvgScriptElementPrototypeDeclaration),
        "SVGImageElement" => install!(SvgImageElementPrototypeDeclaration),
        "HTMLStyleElement" => install!(HtmlStyleElementCompositePrototypeDeclaration),
        "SVGStyleElement" => install!(SvgStyleElementCompositePrototypeDeclaration),
        "HTMLTableElement" => install!(HtmlTableElementCompositePrototypeDeclaration),
        "HTMLHtmlElement" => install!(HtmlHtmlElementPrototypeDeclaration),
        "HTMLAnchorElement" => {
            install!(HtmlAnchorElementCompositePrototypeDeclaration);
        }
        "HTMLAreaElement" => {
            install!(HtmlAreaElementCompositePrototypeDeclaration);
        }
        "HTMLFrameElement" => install!(HtmlFrameElementCompositePrototypeDeclaration),
        "HTMLIFrameElement" => install!(HtmlIFrameElementCompositePrototypeDeclaration),
        "HTMLSourceElement" => install!(HtmlSourceElementCompositePrototypeDeclaration),
        "HTMLEmbedElement" => install!(HtmlEmbedElementCompositePrototypeDeclaration),
        "HTMLBaseElement" => install!(
            HtmlBaseElementUrlPrototypeDeclaration,
            HtmlBaseElementTargetPrototypeDeclaration,
        ),
        "HTMLLinkElement" => {
            install!(HtmlLinkElementCompositePrototypeDeclaration);
        }
        "HTMLMetaElement" => install!(HtmlMetaElementCompositePrototypeDeclaration),
        "HTMLFieldSetElement" => install!(HtmlFieldSetElementCompositePrototypeDeclaration),
        "HTMLDataListElement" => install!(HtmlDataListElementPrototypeDeclaration),
        "HTMLLegendElement" => install!(HtmlLegendElementCompositePrototypeDeclaration),
        "HTMLMeterElement" => install!(HtmlMeterElementCompositePrototypeDeclaration),
        "HTMLProgressElement" => install!(HtmlProgressElementCompositePrototypeDeclaration),
        "HTMLButtonElement" | "HTMLFormElement" => {
            ordered_forms::install_ordered_form_prototype_bindings(
                scope,
                prototype,
                interface_name,
            );
        }
        "HTMLInputElement" => install!(HtmlInputElementCompositePrototypeDeclaration),
        "HTMLOutputElement" => install!(HtmlOutputElementCompositePrototypeDeclaration),
        "HTMLTextAreaElement" => install!(HtmlTextAreaElementCompositePrototypeDeclaration),
        "HTMLTitleElement" => install!(HtmlTitleElementTextPrototypeDeclaration),
        "HTMLDetailsElement" => install!(HtmlDetailsElementCompositePrototypeDeclaration),
        "HTMLDialogElement" => install!(HtmlDialogElementPrototypeDeclaration),
        "HTMLQuoteElement" => install!(HtmlQuoteElementPrototypeDeclaration),
        "HTMLModElement" => install!(HtmlModElementPrototypeDeclaration),
        "HTMLTimeElement" => install!(HtmlTimeElementPrototypeDeclaration),
        "HTMLPreElement" => install!(HtmlPreElementPrototypeDeclaration),
        "HTMLBRElement" => install!(HtmlBrElementPrototypeDeclaration),
        "HTMLOptGroupElement" => install!(
            HtmlOptGroupElementDisabledPrototypeDeclaration,
            HtmlOptGroupElementLabelPrototypeDeclaration,
        ),
        "HTMLOptionElement" => install!(HtmlOptionElementCompositePrototypeDeclaration),
        "HTMLDataElement" => install!(HtmlDataElementValuePrototypeDeclaration),
        "HTMLParamElement" => install!(HtmlParamElementPrototypeDeclaration),
        "HTMLObjectElement" => install!(HtmlObjectElementCompositePrototypeDeclaration),
        "HTMLLabelElement" => install!(HtmlLabelElementCompositePrototypeDeclaration),
        "HTMLMediaElement" => install!(HtmlMediaElementPrototypeDeclaration),
        "HTMLVideoElement" => install!(HtmlVideoElementPrototypeDeclaration),
        "HTMLImageElement" => install!(
            HtmlImageElementCompositePrototypeDeclaration,
        ),
        "HTMLSelectElement" => install!(HtmlSelectElementCompositePrototypeDeclaration),
        "HTMLTableSectionElement" => install!(HtmlTableSectionElementCompositePrototypeDeclaration),
        "HTMLTableRowElement" => install!(HtmlTableRowElementCompositePrototypeDeclaration),
        "HTMLTableColElement" => install!(HtmlTableColElementCompositePrototypeDeclaration),
        "HTMLTableCellElement" => install!(HtmlTableCellElementCompositePrototypeDeclaration),
        "ShadowRoot" => install!(ShadowRootPrototypeReflectionDeclaration),
        "Text" => install!(TextPrototypeReflectionDeclaration),
        "HTMLTrackElement" => install!(HtmlTrackElementPrototypeDeclaration),
        "HTMLSlotElement" => install!(HtmlSlotElementPrototypeDeclaration),
        "HTMLTemplateElement" => install!(HtmlTemplateElementPrototypeDeclaration),
        _ => {}
    }
}
