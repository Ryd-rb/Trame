# Device models

[Hardware](../../progress/provisional/devices/ports-01/work/library/hardware.trame)
requires explicit device grants and typed ports. See the [model and loan
rules](../../progress/provisional/devices/ports-01/work/INTERFACE.md).
The [public GPIO job](../../progress/provisional/self-host/compiler-01/work/cases/ports/gpio.trc)
binds the actual source length and SHA-256 as its private model identity.
A job can select a defined entry without changing the source. It has no
physical port authority.

[Calibration](calibration.trame) provides
`energy(temperature i32, calibrated bool, lo i32, hi i32, estimate u64,
uncertainty u64) -> (status u16, microjoules u64, uncertainty u64)`.
The calibration and temperature use the same caller-selected scale.
The inclusive interval must cover the supplied temperature. Success (0)
returns the caller's estimate and uncertainty unchanged. Missing calibration
(1) and a temperature outside the interval or inverted endpoints (2)
both return two zero payloads. No buffer, service, clock, measurement
or physical prediction is implicit in this routine.
