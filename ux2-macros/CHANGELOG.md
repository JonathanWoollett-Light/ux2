# Changelog

## [0.10.1](https://github.com/JonathanWoollett-Light/ux2/compare/ux2-macros-v0.10.0...ux2-macros-v0.10.1) - 2026-12-20

### Added

- fill the gaps against ux and std's integers

### Fixed

- keep `/` and `pow` in range, and format signed types at their width

## [0.10.0](https://github.com/JonathanWoollett-Light/ux2/compare/ux2-macros-v0.9.1...ux2-macros-v0.10.0) - 2026-12-20

### Fixed

- [**breaking**] rewrite ux2-macros around one description of an integer type

### Other

- implement arithmetic on references with blanket impls

## [0.9.1](https://github.com/JonathanWoollett-Light/ux2/compare/ux2-macros-v0.9.0...ux2-macros-v0.9.1) - 2026-12-20

### Added

- Add no_std support
- Add Default impl

### Other

- check, release and update dependencies as cargo-maintained does
- *(deps)* bump proc-macro2 from 1.0.84 to 1.0.86
- *(deps)* bump proc-macro2 from 1.0.79 to 1.0.84
- *(deps)* bump quote from 1.0.33 to 1.0.35

## [0.9.0](https://github.com/JonathanWoollett-Light/ux2/compare/ux2-macros-v0.8.0...ux2-macros-v0.9.0) (2023-08-30)


### Features

* `From` & `TryFrom` for `usize` & `isize` ([04f5106](https://github.com/JonathanWoollett-Light/ux2/commit/04f51068f24fa6c00c909e55753b24530f525756))
* `From` & `TryFrom` into `usize` & `isize` ([2947c09](https://github.com/JonathanWoollett-Light/ux2/commit/2947c09ff152e6fb55347795afe95447951390d4))
* const `new` constructor ([4be060f](https://github.com/JonathanWoollett-Light/ux2/commit/4be060f21d11fee70e867a683680b563a5fbd101))


### Bug Fixes

* Missing octothorp ([01f93f9](https://github.com/JonathanWoollett-Light/ux2/commit/01f93f9a959b280faf9e41b01c21e053fae53c77))

## [0.8.0](https://github.com/JonathanWoollett-Light/ux2/compare/ux2-macros-v0.7.0...ux2-macros-v0.8.0) (2023-07-02)


### Features

* Compile-time arithmetic ([59669ca](https://github.com/JonathanWoollett-Light/ux2/commit/59669ca492904263c738aa47bbc51ad58142b67d))

## [0.7.0](https://github.com/JonathanWoollett-Light/ux2/compare/ux2-macros-v0.6.0...ux2-macros-v0.7.0) (2023-06-29)


### Features

* Remove re-exports + fixes ([6c75962](https://github.com/JonathanWoollett-Light/ux2/commit/6c75962972891e371f86e2998af4ee3109f4d312))
* Signed `growing_add` & `growing_sub` ([34f1d42](https://github.com/JonathanWoollett-Light/ux2/commit/34f1d42e69d0794f1cf9ae067e39c964e03e7e48))
* Unsigned `growing_add` ([235357e](https://github.com/JonathanWoollett-Light/ux2/commit/235357e1834084df286e7e626d224f03c735c519))

## [0.6.0](https://github.com/JonathanWoollett-Light/ux2/compare/ux2-macros-v0.5.0...ux2-macros-v0.6.0) (2023-05-22)


### Features

* `Neg` ([95de4a1](https://github.com/JonathanWoollett-Light/ux2/commit/95de4a153776d07fa032fec98f9a4c2c50783d0c))
* `wrapping_add` ([e419971](https://github.com/JonathanWoollett-Light/ux2/commit/e41997163d4b729edd39b7c0b770dea33ec568ee))
* `wrapping_sub` ([357c6fd](https://github.com/JonathanWoollett-Light/ux2/commit/357c6fd46740358bb7ac113b28b06ad4e0f16ba0))


### Bug Fixes

* Use `mask` for `wrapping_add` ([c77614f](https://github.com/JonathanWoollett-Light/ux2/commit/c77614f817637a12a1601202a1ce08d00e5cb210))

## [0.5.0](https://github.com/JonathanWoollett-Light/ux2/compare/ux2-macros-v0.4.0...ux2-macros-v0.5.0) (2023-04-16)


### Features

* `checked_add` ([2cdd098](https://github.com/JonathanWoollett-Light/ux2/commit/2cdd09836cd699c73cc3d0832b3338b906eebb15))
* `checked_div` ([86e9cb4](https://github.com/JonathanWoollett-Light/ux2/commit/86e9cb41355fc81a5e5193c7592506082cc77d81))
* `checked_mul` ([4648047](https://github.com/JonathanWoollett-Light/ux2/commit/4648047b47b85190ea7b07ed74a7604df510e3af))
* `checked_sub` ([8c49ea4](https://github.com/JonathanWoollett-Light/ux2/commit/8c49ea42c29ed568545eb3310eb0b6428aff048e))
* Pow ([bafbb8b](https://github.com/JonathanWoollett-Light/ux2/commit/bafbb8b8ab0dcfbc54e98b771806a728c479d067))

## [0.4.0](https://github.com/JonathanWoollett-Light/ux2/compare/ux2-macros-v0.3.0...ux2-macros-v0.4.0) (2023-04-15)


### Features

* Serde ([a7ef7d6](https://github.com/JonathanWoollett-Light/ux2/commit/a7ef7d604684d782970fb7cae7ecb648faf12dc8))

## [0.3.0](https://github.com/JonathanWoollett-Light/ux2/compare/ux2-macros-v0.2.0...ux2-macros-v0.3.0) (2023-04-15)


### Features

* Div ([9dd3816](https://github.com/JonathanWoollett-Light/ux2/commit/9dd3816e97f60b9ae0dde126403617bebf274c61))
* from_str_radix ([3cbb752](https://github.com/JonathanWoollett-Light/ux2/commit/3cbb75246be5fd8a95ec5f790f73a9ac2a122928))
* Mul ([48dbcbf](https://github.com/JonathanWoollett-Light/ux2/commit/48dbcbf42e33aedc3490c05fb8273533fb941207))
* num-traits ([6533b9f](https://github.com/JonathanWoollett-Light/ux2/commit/6533b9f0a9facc4f72005e34620059325cbf086d))
* Rem ([e3bf4db](https://github.com/JonathanWoollett-Light/ux2/commit/e3bf4dba18b793f541267186821e221834e321b6))
* to/from be/le/ne bytes ([57c70ee](https://github.com/JonathanWoollett-Light/ux2/commit/57c70ee4eeff87fcff0fdd35579de1712a69e647))


### Bug Fixes

* Macro argument handling ([08d5e99](https://github.com/JonathanWoollett-Light/ux2/commit/08d5e99a3ce04b67321701a90ecaaa9a3eb5e963))

## 0.2.0 (2023-04-15)


### Features

* BitXor ([bcb7ce8](https://github.com/JonathanWoollett-Light/ux2/commit/bcb7ce8fc4e5220e5f4e3c7ffe6e98fd2ec26636))
* Sub ([9f32d00](https://github.com/JonathanWoollett-Light/ux2/commit/9f32d008d4cf7cf4de04aa85a4e9c911239779c5))


### Miscellaneous Chores

* release 0.2.0 ([71d2c37](https://github.com/JonathanWoollett-Light/ux2/commit/71d2c37f842ce3d84fe46272c15ead5cfbd10b0f))
