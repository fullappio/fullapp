# module/build/src/render/shaders.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 99 — `pub fn dart(self) -> &'static str {`

```text
generateShaderAnimModeProp (0x470f4c).
```

## ligne 109 — `pub struct ShaderSettings {`

```text
FFShaderProperties as the rebuild keeps it. The defaults are the wrapper's
(FFShaderWrapperClass.defaultProto 0xedfdfc: preset mode, Ripple, Continuous, asset source).
```

## ligne 129 — `pub cache: Option<bool>,`

```text
"Cache"; the fill sets it on (0xedfbdc), the wrapper leaves it unset.
```

## ligne 134 — `pub tap: TapAnimation,`

```text
"Tap Animation" (buildTapAnimationEditors 0xc9da9c): every field starts unset.
```

## ligne 141 — `pub values: Vec<(String, f64)>,`

```text
The preset's parameters (FFShaderParam rows): numbers, then colours, in the definition's
order (buildDefaultShaderParams 0xca3b2c).
```

## ligne 188 — `pub fn fill_defaults() -> ShaderSettings {`

```text
FFShaderFillClass.defaultProto (0xedfbdc): Gritty Gradient, Continuous, cache on.
```

## ligne 215 — `pub fn default_params(preset: &str) -> (Vec<(String, f64)>, Vec<(String, ColorRef)>) {`

```text
buildDefaultShaderParams (0xca3b2c): every default number, then every default colour.
```
