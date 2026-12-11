# Tuple structs

A tuple struct wraps positional fields without names, handy for a newtype: a distinct type around one value.

`Meters` wraps an `f64`. Implement `add_meters` (sum of two distances) and `to_km` (metres divided by 1000).

## Examples

- `add_meters(Meters(2.5), Meters(1.5))` is `Meters(4.0)`.
- `to_km(Meters(2500.0))` is `2.5`.

## Rust tip

Access the single field by position: `m.0`. Construct with `Meters(value)`.
