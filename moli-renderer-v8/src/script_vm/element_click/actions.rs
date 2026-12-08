use super::*;
use crate::native_bridge::huaibao_input::{ElementInputTarget,PointerAction};

impl ScriptVm {
    /// 读取真实鼠标按钮掩码；无参数，返回当前buttons，无错误或变更；供轨迹移动保留按压状态，不在JS包装保存副本。
    pub(crate) fn huaibao_mouse_buttons(&self)->i32{self.pressed_mouse_buttons}

    /// 校验并准备真实元素输入；target为排队前的文档快照，返回根坐标/文档链，失效、无真实布局、无可见矩形或遮挡返回错误；先校验再滚动，复用既有frame矩阵及命中算法。
    fn prepare_huaibao_pointer(&mut self,target:ElementInputTarget)->Result<RendererPreparedPointerClick,String>{
        {
            let host=self._context_host.borrow();
            if !target.is_current(&host){return Err("native input target is stale".into());}
            if !host.layout_policy().uses_real_layout(){return Err("native element input requires real layout".into());}
            host.ensure_current_geometry().map_err(|error|error.to_string())?;
        }
        self.with_default_context_scope(|scope,host|Ok(scroll_node_into_view_at_center(scope,host,target.handle)?))
            .map_err(|error|error.to_string())?.ok_or("native input target has no visible rectangle")?;
        if !target.is_current(&self._context_host.borrow()){return Err("native input target changed during preparation".into());}
        self.prepare_pointer_click_geometry(target.handle).map_err(|error|format!("{error:?}"))
    }

    /// 分派一个真实鼠标阶段；参数为根坐标、阶段及buttons，返回完成结果，失败传播；使用既有pointer/兼容mouse/capture/默认动作，不手工派发事件。
    fn huaibao_mouse_phase(&mut self,x:f64,y:f64,event:&str,buttons:i32)->Result<(),String>{
        self.dispatch_mouse_event_at_point_with_pointer_and_modifiers(x,y,event,0,Some(buttons),i32::from(event!="mousemove"),0.0,0.0,RendererPointerEventProperties::default(),0)
            .map(|_|()).map_err(|error|error.to_string())
    }

    /// 执行单次元素动作；target为可选原生目标，action为左键动作，返回完成结果，状态冲突/失效/几何错误拒绝；只有按下后的失败清理本机按钮，绝不向后继文档补发释放。
    pub(crate) fn perform_huaibao_pointer(&mut self,target:Option<ElementInputTarget>,action:PointerAction)->Result<(),String>{
        if action!=PointerAction::Up {
            if self.pressed_mouse_buttons!=0{return Err("native pointer is already pressed".into());}
            let target=target.ok_or("native pointer input requires a target")?;
            let click=self.prepare_huaibao_pointer(target)?;
            if action==PointerAction::Click {
                return self.dispatch_prepared_element_click(click).map(|_|()).map_err(|error|format!("{error:?}"));
            }
            let result=(||{
                self.huaibao_mouse_phase(click.root_x,click.root_y,"mousemove",0)?;
                if !target.is_current(&self._context_host.borrow())||!self.click_documents_are_current(&click){return Err("native pointer target changed before press".into());}
                self.huaibao_mouse_phase(click.root_x,click.root_y,"mousedown",1)?;
                if !self.click_documents_are_current(&click){return Err("native pointer document changed during press".into());}
                self.element_pointer_press=Some(click);Ok(())
            })();
            if result.is_err(){clear_input_dispatch_state(self);}
            return result;
        }
        if self.pressed_mouse_buttons&1==0 {self.element_pointer_press=None;return Err("native pointer is not pressed".into());}
        let result=(||{
            let press=self.element_pointer_press.clone().ok_or("pointerUp requires a native pointerDown")?;
            if !self.click_documents_are_current(&press){return Err("native pointer pressed document is stale".into());}
            let (x,y)=if let Some(target)=target {
                let next=self.prepare_huaibao_pointer(target)?;
                self.huaibao_mouse_phase(next.root_x,next.root_y,"mousemove",self.pressed_mouse_buttons)?;
                (next.root_x,next.root_y)
            }else{self.mouse_root_position.unwrap_or((press.root_x,press.root_y))};
            if !self.click_documents_are_current(&press){return Err("native pointer document changed before release".into());}
            self.huaibao_mouse_phase(x,y,"mouseup",self.pressed_mouse_buttons&!1)
        })();
        self.element_pointer_press=None;
        if result.is_err(){clear_input_dispatch_state(self);}
        result
    }
}
