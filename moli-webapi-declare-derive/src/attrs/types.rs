use syn::spanned::Spanned;
use syn::{Error, Expr, ExprLit, Field, Lit, LitInt, LitStr, Path, Token};

pub(crate) type ReceiverAttr = Path;

#[derive(Clone)]
pub(crate) enum ObjectRole {
    Instance(Path),
    Plain,
    /// 传给内部构造器的字典：没有原型，缺少的成员不会读到页面放在 `Object.prototype` 上的值。
    Dictionary,
    Fragment,
}

impl ObjectRole {
    pub(crate) fn interface(&self) -> Option<&Path> {
        match self {
            Self::Instance(interface) => Some(interface),
            Self::Plain | Self::Dictionary | Self::Fragment => None,
        }
    }
}

fn resolve_interface_receiver(
    receiver: &mut Option<ReceiverAttr>,
    interface: Option<&Path>,
    shorthand: Option<proc_macro2::Span>,
) -> Result<(), Error> {
    if let Some(span) = shorthand {
        if receiver.is_some() {
            return Err(Error::new(span, "receiver can only be specified once"));
        }
        let interface = interface.ok_or_else(|| {
            Error::new(span, "receiver shorthand requires an interface descriptor")
        })?;
        *receiver = Some(syn::parse_quote!(#interface::is_instance));
    }
    Ok(())
}

#[derive(Clone)]
pub(crate) enum ConstructorAttr {
    Illegal,
    Callback(Path),
}

#[derive(Clone)]
pub(crate) enum ValueInitAttr {
    Null,
    Object,
    NullObject,
    Array,
    Undefined,
    True,
    False,
    Zero,
    EmptyString,
    String(LitStr),
}

#[derive(Clone)]
pub(crate) enum ConstructorDefaultAttr {
    Default,
    Expr(Box<Expr>),
}

#[derive(Clone, Copy, Default)]
pub(crate) enum RenameRule {
    None,
    #[default]
    CamelCase,
}

#[derive(Default)]
pub(crate) struct ObjectAttrs {
    pub(crate) receiver: Option<ReceiverAttr>,
    pub(crate) role: Option<ObjectRole>,
    pub(crate) prototype: Option<Expr>,
    /// 报错文案中的接口名；`fragment` 省略时取 `prototype`。声明必须每个 realm 只安装一次。
    pub(crate) error_context: Option<Expr>,
    pub(crate) own_to_string_tag: Option<Expr>,
    pub(crate) fallback_to_string_tag: Option<Expr>,
    pub(crate) readonly_to_string_tag: bool,
    pub(crate) scope_lifetime: Option<syn::Lifetime>,
    pub(crate) require_prototype: bool,
    pub(crate) rename_all: RenameRule,
    pub(crate) default_data_properties: bool,
    pub(crate) default_enumerable: bool,
    pub(crate) no_dynamic_constructor: bool,
}

#[derive(Default)]
pub(crate) struct FunctionTemplateAttrs {
    pub(crate) interface: Option<Path>,
    pub(crate) receiver: Option<ReceiverAttr>,
    pub(crate) name: Option<LitStr>,
    pub(crate) constructor: Option<ConstructorAttr>,
    pub(crate) constructor_length: Option<i32>,
    pub(crate) intrinsic_prototype_parent: Option<Expr>,
    pub(crate) prototype_to_string_tag: Option<LitStr>,
    pub(crate) readonly_prototype: bool,
    pub(crate) rename_all: RenameRule,
    pub(crate) default_enumerable: bool,
}

/// A field has exactly one installation role. Alias and intrinsic payloads
/// belong to that role instead of being optional flags alongside other kinds.
#[derive(Clone, Default)]
pub(crate) enum FieldKind {
    #[default]
    Input,
    Method,
    StaticMethod,
    Constant,
    AccessorProperty,
    NativeDataProperty,
    IntrinsicDataProperty(Box<Expr>),
    DataProperty,
    Alias(LitStr),
    Hidden,
    Slot,
    Prototype,
    ToStringTag,
}

#[derive(Clone, Copy, Default)]
pub(crate) struct FieldDefaults<'a> {
    pub(crate) interface: Option<&'a Path>,
    pub(crate) receiver: Option<&'a ReceiverAttr>,
    pub(crate) error_context: Option<&'a Expr>,
    pub(crate) checks_arguments: bool,
    pub(crate) data_properties: bool,
    pub(crate) enumerable: bool,
}

#[derive(Clone, Default)]
pub(crate) struct FieldAttrs {
    pub(crate) error_context: Option<Expr>,
    /// 没有 receiver 检查的对象成员是否仍要核对参数个数；命名空间对象（如 `CSS`）为真。
    pub(crate) checks_arguments: bool,
    pub(crate) interface: Option<Path>,
    pub(crate) receiver: Option<ReceiverAttr>,
    pub(crate) returns_promise: bool,
    /// 不把非 Promise 结果包成 Promise；用于框架脱离后 Chrome 返回 `undefined` 的成员。
    pub(crate) raw_promise: bool,
    /// 接收者与参数个数由回调自行检查，声明层不提前抛错。
    pub(crate) self_checked: bool,
    pub(crate) kind: FieldKind,
    pub(crate) enumerable: bool,
    pub(crate) readonly: bool,
    pub(crate) dont_delete: bool,
    pub(crate) name: Option<Expr>,
    pub(crate) symbol: Option<LitStr>,
    pub(crate) function_name: Option<LitStr>,
    pub(crate) length: Option<i32>,
    pub(crate) callback: Option<Path>,
    pub(crate) getter: Option<Path>,
    pub(crate) getter_value: Option<Expr>,
    pub(crate) setter: Option<Path>,
    pub(crate) data: Option<Expr>,
    pub(crate) setter_data: Option<Expr>,
    pub(crate) value: Option<Expr>,
    pub(crate) init: Option<ValueInitAttr>,
    pub(crate) constructor_default: Option<ConstructorDefaultAttr>,
}

impl FieldAttrs {
    pub(crate) fn inherit_receiver(
        &mut self,
        receiver: Option<&ReceiverAttr>,
    ) -> Result<(), Error> {
        if matches!(self.kind, FieldKind::Method | FieldKind::AccessorProperty) {
            self.receiver = self.receiver.take().or_else(|| receiver.cloned());
        }
        if (self.receiver.is_some() || self.returns_promise)
            && let Some(getter_value) = &self.getter_value
        {
            return Err(Error::new(
                getter_value.span(),
                "receiver and returns_promise require a Rust callback, not getter_value",
            ));
        }
        Ok(())
    }

    pub(crate) fn has_installation_kind(&self) -> bool {
        !matches!(self.kind, FieldKind::Input)
    }

    fn set_kind(&mut self, kind: FieldKind, span: proc_macro2::Span) -> Result<(), Error> {
        if self.has_installation_kind() {
            // Repeating a flag remains harmless; payload-bearing kinds must
            // appear once so later attributes cannot silently replace values.
            if std::mem::discriminant(&self.kind) != std::mem::discriminant(&kind) {
                return Err(Error::new(
                    span,
                    "field can only declare one installation kind",
                ));
            }
            match kind {
                FieldKind::Alias(_) => {
                    return Err(Error::new(span, "field alias can only be specified once"));
                }
                FieldKind::IntrinsicDataProperty(_) => {
                    return Err(Error::new(
                        span,
                        "field intrinsic_data_property can only be specified once",
                    ));
                }
                _ => {}
            }
        }
        self.kind = kind;
        Ok(())
    }

    pub(crate) fn has_installation_attribute(&self) -> bool {
        self.receiver.is_some()
            || self.returns_promise
            || self.enumerable
            || self.readonly
            || self.dont_delete
            || matches!(self.kind, FieldKind::Alias(_))
            || self.name.is_some()
            || self.symbol.is_some()
            || self.function_name.is_some()
            || self.length.is_some()
            || self.callback.is_some()
            || self.getter.is_some()
            || self.getter_value.is_some()
            || self.setter.is_some()
            || self.data.is_some()
            || self.setter_data.is_some()
            || self.value.is_some()
            || self.init.is_some()
    }
}
