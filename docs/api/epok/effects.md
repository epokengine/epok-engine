# Epok API: Effects

> **Header:** `"effects.hpp"` · **Tier:** Epok runtime API · **Source:** [open header](../../../runtime/effects.hpp)

This module covers runtime effects and their deterministic playback state. It documents 4 public callables declared directly in this header.

## Declared types

`epok::FogEnvironment`, `epok::UvVertex`

## Callable index

- [`epok::fog_color`](#epok-fog-color-1) — Performs `fog color` as part of runtime effects and their deterministic playback state.
- [`epok::scroll_triangle`](#epok-scroll-triangle-1) — Clock-locked scrolling: `speed` Q12 cycles per second at simulation `ticks`.
- [`epok::uv_scroll_offset`](#epok-uv-scroll-offset-1) — One axis' Q12 texture offset (0..4095) at `ticks`: phase `start` (in uv_scroll_period units per cycle) at tick `anchor`, then `speed` Q12 cycles per second.
- [`epok::wrap_uv_triangle`](#epok-wrap-uv-triangle-1) — Shift UVs by `offset` (Q12, 0..4095 per axis) and split at texture wrap boundaries before converting UV to 8-bit page pixels.

<a id="epok-fog-color-1"></a>

## `epok::fog_color`

**Purpose.** Performs `fog color` as part of runtime effects and their deterministic playback state.

**Exact declaration**

```cpp
template<class Color>inline Color fog_color(Color color,int32_t depth)
```

- **Declared at:** [line 9](../../../runtime/effects.hpp#L9)
- **Kind:** `function template`; qualifiers: `template`

**Parameters**

| Name | Type | Role | Meaning |
| --- | --- | --- | --- |
| `color` | `Color` | Input | Value supplied for `color`. See the exact type and module contract. |
| `depth` | `int32_t` | Input | Value supplied for `depth`. See the exact type and module contract. |

**Returns.** Returns `Color`. Check the purpose and failure notes before using the value.

**Use it when.** You need runtime effects and their deterministic playback state and the preconditions in the declaration are already satisfied.

**Usage pattern**

```cpp
#include "effects.hpp"

// Replace these template arguments with types or values accepted by the declaration:
// Color

// Assume these named values have been initialized with valid data:
// Color color
// int32_t depth

auto result = epok::fog_color<Color>(color, depth);
```

**Why choose it.** Template dispatch is resolved at compile time and normally adds no runtime indirection.

**Trade-offs and warnings.** Every instantiated type must satisfy the header's compile-time requirements; extra instantiations can increase code size.

<a id="epok-scroll-triangle-1"></a>

## `epok::scroll_triangle`

**Purpose.** Clock-locked scrolling: `speed` Q12 cycles per second at simulation `ticks`.

**Exact declaration**

```cpp
template<class Emit>void scroll_triangle(const UvVertex* input,const int32_t* speed,uint32_t ticks,Emit emit)
```

- **Declared at:** [line 40](../../../runtime/effects.hpp#L40)
- **Kind:** `function template`; qualifiers: `template`

**Parameters**

| Name | Type | Role | Meaning |
| --- | --- | --- | --- |
| `input` | `const UvVertex *` | Input | Value supplied for `input`. See the exact type and module contract. |
| `speed` | `const int32_t *` | Input | Value supplied for `speed`. See the exact type and module contract. |
| `ticks` | `uint32_t` | Input | Value supplied for `ticks`. See the exact type and module contract. |
| `emit` | `Emit` | Input | Value supplied for `emit`. See the exact type and module contract. |

**Returns.** No value is returned; observe the documented state change or callback.

**Use it when.** You need runtime effects and their deterministic playback state and the preconditions in the declaration are already satisfied.

**Usage pattern**

```cpp
#include "effects.hpp"

// Replace these template arguments with types or values accepted by the declaration:
// Emit

// Assume these named values have been initialized with valid data:
// const UvVertex * input
// const int32_t * speed
// uint32_t ticks
// Emit emit

epok::scroll_triangle<Emit>(input, speed, ticks, emit);
```

**Why choose it.** Template dispatch is resolved at compile time and normally adds no runtime indirection.

**Trade-offs and warnings.** Every instantiated type must satisfy the header's compile-time requirements; extra instantiations can increase code size. Pointer/reference arguments are borrowed unless the source contract says otherwise; keep them valid for the complete operation and never assume null is accepted.

<a id="epok-uv-scroll-offset-1"></a>

## `epok::uv_scroll_offset`

**Purpose.** One axis' Q12 texture offset (0..4095) at `ticks`: phase `start` (in uv_scroll_period units per cycle) at tick `anchor`, then `speed` Q12 cycles per second.

**Details.** With anchor and start zero this is the original clock-locked offset, bit for bit.

**Exact declaration**

```cpp
inline int32_t uv_scroll_offset(int32_t speed,uint32_t ticks,uint32_t anchor,int32_t start)
```

- **Declared at:** [line 21](../../../runtime/effects.hpp#L21)
- **Kind:** `function decl`

**Parameters**

| Name | Type | Role | Meaning |
| --- | --- | --- | --- |
| `speed` | `int32_t` | Input | Value supplied for `speed`. See the exact type and module contract. |
| `ticks` | `uint32_t` | Input | Value supplied for `ticks`. See the exact type and module contract. |
| `anchor` | `uint32_t` | Input | Value supplied for `anchor`. See the exact type and module contract. |
| `start` | `int32_t` | Input | Value supplied for `start`. See the exact type and module contract. |

**Returns.** Returns `int32_t`. Check the purpose and failure notes before using the value.

**Use it when.** With anchor and start zero this is the original clock-locked offset, bit for bit.

**Usage pattern**

```cpp
#include "effects.hpp"

// Assume these named values have been initialized with valid data:
// int32_t speed
// uint32_t ticks
// uint32_t anchor
// int32_t start

auto result = epok::uv_scroll_offset(speed, ticks, anchor, start);
```

**Why choose it.** It provides direct, allocation-conscious access to runtime effects and their deterministic playback state. No exception-based error path is implied by the signature.

**Trade-offs and warnings.** Call it only in the lifecycle phase described by the module. Validate indices, capacities and object state before use.

<a id="epok-wrap-uv-triangle-1"></a>

## `epok::wrap_uv_triangle`

**Purpose.** Shift UVs by `offset` (Q12, 0..4095 per axis) and split at texture wrap boundaries before converting UV to 8-bit page pixels.

**Details.** At most four cells and bounded eight-vertex clip buffers, no heap allocation.

**Exact declaration**

```cpp
template<class Emit>void wrap_uv_triangle(const UvVertex* input,const int32_t* offset,Emit emit)
```

- **Declared at:** [line 28](../../../runtime/effects.hpp#L28)
- **Kind:** `function template`; qualifiers: `template`

**Parameters**

| Name | Type | Role | Meaning |
| --- | --- | --- | --- |
| `input` | `const UvVertex *` | Input | Value supplied for `input`. See the exact type and module contract. |
| `offset` | `const int32_t *` | Input | Value supplied for `offset`. See the exact type and module contract. |
| `emit` | `Emit` | Input | Value supplied for `emit`. See the exact type and module contract. |

**Returns.** No value is returned; observe the documented state change or callback.

**Use it when.** At most four cells and bounded eight-vertex clip buffers, no heap allocation.

**Usage pattern**

```cpp
#include "effects.hpp"

// Replace these template arguments with types or values accepted by the declaration:
// Emit

// Assume these named values have been initialized with valid data:
// const UvVertex * input
// const int32_t * offset
// Emit emit

epok::wrap_uv_triangle<Emit>(input, offset, emit);
```

**Why choose it.** Template dispatch is resolved at compile time and normally adds no runtime indirection.

**Trade-offs and warnings.** Every instantiated type must satisfy the header's compile-time requirements; extra instantiations can increase code size. Pointer/reference arguments are borrowed unless the source contract says otherwise; keep them valid for the complete operation and never assume null is accepted.
