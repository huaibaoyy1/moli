use super::*;

/// 无参数，无返回值；断言失败或脚本异常时 panic；保留同一实例验证原型访问器与动态校验状态，避免重新读取对象掩盖快照错误。
#[test]
fn validity_state_prototype_flags_preserve_live_control_and_internals_state() {
    let mut vm = new_storage_test_vm("https://validity-state.test/");
    let result = vm.eval(r#"
      (() => {
        const assert = (condition, message) => { if (!condition) throw new Error(message); };
        const flags = ["valueMissing", "typeMismatch", "patternMismatch", "tooLong", "tooShort", "rangeUnderflow", "rangeOverflow", "stepMismatch", "badInput", "customError", "valid"];
        const input = document.createElement("input");
        const validity = input.validity;
        assert(validity instanceof ValidityState, "input validity brand");
        assert(Object.keys(validity).length === 0, "input validity has no own enumerable flags");
        for (const name of flags) {
          const descriptor = Object.getOwnPropertyDescriptor(ValidityState.prototype, name);
          assert(typeof descriptor?.get === "function" && descriptor.set === undefined, `${name} readonly getter`);
          assert(descriptor.enumerable && descriptor.configurable, `${name} accessor descriptor`);
          const before = validity[name];
          assert(Reflect.set(validity, name, !before) === false && validity[name] === before, `${name} readonly value`);
          for (const receiver of [{}, ValidityState.prototype, input]) {
            let rejected = false;
            try { descriptor.get.call(receiver); } catch (error) { rejected = error instanceof TypeError; }
            assert(rejected, `${name} rejects incompatible receiver`);
          }
        }
        assert(!validity.customError && validity.valid, "input initially valid");
        input.setCustomValidity("bad value");
        assert(input.validity === validity, "input validity identity is stable");
        assert(validity.customError && !validity.valid, "retained input validity becomes invalid");
        input.setCustomValidity("");
        assert(!validity.customError && validity.valid, "retained input validity becomes valid");
        input.required = true;
        assert(validity.valueMissing && !validity.valid, "retained input validity reflects required");
        input.value = "filled";
        assert(!validity.valueMissing && validity.valid, "retained input validity reflects value");
        class FaceValidityElement extends HTMLElement {
          static formAssociated = true;
          constructor() { super(); this.internals = this.attachInternals(); }
        }
        customElements.define("face-validity-probe", FaceValidityElement);
        const internals = new FaceValidityElement().internals;
        const internalValidity = internals.validity;
        assert(Object.keys(internalValidity).length === 0, "internals validity has no own enumerable flags");
        internals.setValidity({ customError: true }, "bad internals value");
        assert(internals.validity === internalValidity, "internals validity identity is stable");
        assert(internalValidity.customError && !internalValidity.valid, "retained internals validity becomes invalid");
        internals.setValidity({});
        assert(!internalValidity.customError && internalValidity.valid, "retained internals validity becomes valid");
        return "ok";
      })()
    "#).expect("ValidityState 原型与动态状态回归应执行成功");
    assert_eq!(result, "ok");
}
