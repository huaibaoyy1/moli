use anyhow::Result;
use moli_webapi_declare::WebApiObject;
use crate::native_bridge::huaibao_dom::{get_shadow_root, query_all};

#[derive(Default, WebApiObject)]
#[webapi(plain)]
struct Dom {
    #[webapi(method = "getShadowRoot", length = 1, callback = get_shadow_root)]
    get_shadow_root: (),
    #[webapi(method = "queryAll", length = 1, callback = query_all)]
    query_all: (),
}

/// 创建当前Window的原生DOM查询容器；scope为所属Realm，返回绑定对象，分配失败传播；不安装到标准DOM原型或Worker。
pub(super) fn build<'s>(scope: &mut v8::PinScope<'s, '_>) -> Result<v8::Local<'s, v8::Object>> { Ok(Dom::default().bind(scope)?) }
