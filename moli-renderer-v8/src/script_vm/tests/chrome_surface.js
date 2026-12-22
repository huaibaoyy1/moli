(() => {
  const fails = call => { try { call(); return 'accepted'; } catch (error) { return `${error.name}: ${error.message}`; } };
  const style = document.createElement('div').style;
  style.cssText = '-webkit-box-shadow: 1px 1px red; -webkit-animation-name: spin';
  const gl = document.createElement('canvas').getContext('webgl');
  const program = gl.createProgram(), shader = gl.createShader(gl.VERTEX_SHADER);
  gl.attachShader(program, shader);
  gl.deleteShader(shader);
  const attached = [gl.isShader(shader), gl.getShaderParameter(shader, gl.DELETE_STATUS)];
  gl.detachShader(program, shader);
  return JSON.stringify({
    policy: [FeaturePolicy === PermissionsPolicy, FeaturePolicy.name, String(document.featurePolicy), document.featurePolicy.allowsFeature('geolocation')],
    style: [...style],
    shader: [...attached, gl.isShader(shader), gl.getError()],
    clone: fails(() => { const used = new Request('https://surface.test/', { method: 'POST', body: 'x' }); used.text(); used.clone(); }),
    observer: 'takeRecords' in ResizeObserver.prototype,
    mathml: 'onstorage' in MathMLElement.prototype
  });
})()
