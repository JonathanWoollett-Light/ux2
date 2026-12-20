# Changelog

## [0.9.1](https://github.com/JonathanWoollett-Light/ux2/compare/ux2-v0.9.0...ux2-v0.9.1) - 2026-12-20

### Added

- fill the gaps against ux and std's integers

### Fixed

- keep `/` and `pow` in range, and format signed types at their width

## [0.9.0](https://github.com/JonathanWoollett-Light/ux2/compare/ux2-v0.8.7...ux2-v0.9.0) - 2026-12-20

### Added

- make ux2 no_std without the std feature

### Fixed

- build the 16-, 32- and 64-bit benchmarks
- [**breaking**] rewrite ux2-macros around one description of an integer type

### Other

- refresh the README's example, badges and compile times

## [0.8.7](https://github.com/JonathanWoollett-Light/ux2/compare/ux2-v0.8.6...ux2-v0.8.7) - 2026-12-20

### Fixed

- draw the benchmark's random numbers with rand::random

### Other

- bump the dependencies group across 1 directory with 2 updates

## [0.8.6](https://github.com/JonathanWoollett-Light/ux2/compare/ux2-v0.8.5...ux2-v0.8.6) - 2026-12-20

### Added

- Add no_std support

### Other

- add CI and MSRV shields to the README and fix its markdownlint issues
- drop an any() around a single cfg condition
- fix the list and bare links that rustdoc and clippy deny
- check, release and update dependencies as cargo-maintained does
- *(deps)* bump serde from 1.0.203 to 1.0.208
- *(deps)* bump serde from 1.0.199 to 1.0.203
- *(deps)* bump serde from 1.0.197 to 1.0.199
- *(deps)* bump serde from 1.0.193 to 1.0.197
- *(deps)* bump serde from 1.0.188 to 1.0.193

## [0.8.3](https://github.com/JonathanWoollett-Light/ux2/compare/ux2-v0.8.2...ux2-v0.8.3) (2023-08-30)


### Bug Fixes

* CI fixes and refactor ([bec2449](https://github.com/JonathanWoollett-Light/ux2/commit/bec2449d0984458689c91a5bbcc623330ff9f079))

## [0.8.2](https://github.com/JonathanWoollett-Light/ux2/compare/ux2-v0.8.1...ux2-v0.8.2) (2023-07-03)


### Bug Fixes

* Changed default to fix doc.rs build ([d0cab69](https://github.com/JonathanWoollett-Light/ux2/commit/d0cab69b1fd61395cc27bbfaa4d0d1d6eedc7f37))

## [0.8.1](https://github.com/JonathanWoollett-Light/ux2/compare/ux2-v0.8.0...ux2-v0.8.1) (2023-07-02)


### Bug Fixes

* Changed default to fix doc.rs build ([29ad19e](https://github.com/JonathanWoollett-Light/ux2/commit/29ad19e2381a668b66b89fba73477d8471cdd5ce))

## [0.8.0](https://github.com/JonathanWoollett-Light/ux2/compare/ux2-v0.7.0...ux2-v0.8.0) (2023-07-02)


### Features

* Compile-time arithmetic ([59669ca](https://github.com/JonathanWoollett-Light/ux2/commit/59669ca492904263c738aa47bbc51ad58142b67d))
* Update ux2-macro version ([1ec6819](https://github.com/JonathanWoollett-Light/ux2/commit/1ec6819226d56106670d3dd5220ab90c6d55c79b))

## [0.7.0](https://github.com/JonathanWoollett-Light/ux2/compare/ux2-v0.6.0...ux2-v0.7.0) (2023-06-29)


### Features

* Update ux2-macro version ([4ef7b31](https://github.com/JonathanWoollett-Light/ux2/commit/4ef7b311fedde4afc35255c9242e7d21302f3930))

## [0.6.0](https://github.com/JonathanWoollett-Light/ux2/compare/ux2-v0.5.0...ux2-v0.6.0) (2023-05-22)


### Features

* Update ux2-macro version ([dbd4e91](https://github.com/JonathanWoollett-Light/ux2/commit/dbd4e91e6eb6c6a06e50aef0a6ef236d196213ef))

## [0.5.0](https://github.com/JonathanWoollett-Light/ux2/compare/ux2-v0.4.0...ux2-v0.5.0) (2023-04-16)


### Features

* Update ux2-macro version ([8d41ca7](https://github.com/JonathanWoollett-Light/ux2/commit/8d41ca70f8957995941115d0bf09ab2169572096))

## [0.4.0](https://github.com/JonathanWoollett-Light/ux2/compare/ux2-v0.3.0...ux2-v0.4.0) (2023-04-15)


### Features

* Serde ([a7ef7d6](https://github.com/JonathanWoollett-Light/ux2/commit/a7ef7d604684d782970fb7cae7ecb648faf12dc8))
* Update ux2-macro version ([6630f6e](https://github.com/JonathanWoollett-Light/ux2/commit/6630f6e69daca0954bf417d5a2456f679c6bfcaf))

## [0.3.0](https://github.com/JonathanWoollett-Light/ux2/compare/ux2-v0.2.0...ux2-v0.3.0) (2023-04-15)


### Features

* from_str_radix ([3cbb752](https://github.com/JonathanWoollett-Light/ux2/commit/3cbb75246be5fd8a95ec5f790f73a9ac2a122928))
* num-traits ([6533b9f](https://github.com/JonathanWoollett-Light/ux2/commit/6533b9f0a9facc4f72005e34620059325cbf086d))
* to/from be/le/ne bytes ([57c70ee](https://github.com/JonathanWoollett-Light/ux2/commit/57c70ee4eeff87fcff0fdd35579de1712a69e647))
* Update ux2-macro version ([6a55ad5](https://github.com/JonathanWoollett-Light/ux2/commit/6a55ad5020cf8a1893dec13a70d647b519a7c5cd))

## 0.2.0 (2023-04-15)


### Features

* Update ux2-macro version ([98f99d4](https://github.com/JonathanWoollett-Light/ux2/commit/98f99d40e46f24e5f97613ab1635e15c4874692b))


### Miscellaneous Chores

* release 0.2.0 ([71d2c37](https://github.com/JonathanWoollett-Light/ux2/commit/71d2c37f842ce3d84fe46272c15ead5cfbd10b0f))
