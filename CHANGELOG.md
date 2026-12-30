# Changelog

Toutes les versions notables de ce projet sont documentées ici.
Le format suit [Keep a Changelog](https://keepachangelog.com/fr/1.1.0/) et la version suit le [SemVer](https://semver.org/lang/fr/).

Ce fichier est mis à jour automatiquement par [release-please](https://github.com/googleapis/release-please) (`.github/workflows/release-please.yml`) à chaque release.

## [0.6.2](https://github.com/damienmillet/rpumpkin/compare/v0.6.1...v0.6.2) (2026-12-30)


### Documentation

* slim down README now that docs/ holds the details ([#107](https://github.com/damienmillet/rpumpkin/issues/107)) ([91433e0](https://github.com/damienmillet/rpumpkin/commit/91433e0429b81e18c0163c3700fc6f0270c1ec09))

## [0.6.1](https://github.com/damienmillet/rpumpkin/compare/v0.6.0...v0.6.1) (2026-12-30)


### Documentation

* add multilingual documentation in docs/en and docs/fr ([#104](https://github.com/damienmillet/rpumpkin/issues/104)) ([0f94776](https://github.com/damienmillet/rpumpkin/commit/0f947766fc3cd317db97858a4530d696534b4429))

## [0.6.0](https://github.com/damienmillet/rpumpkin/compare/v0.5.0...v0.6.0) (2026-12-29)


### Features

* add autoplant feature for dropped seeds (autoplant) ([#101](https://github.com/damienmillet/rpumpkin/issues/101)) ([8011e85](https://github.com/damienmillet/rpumpkin/commit/8011e8521612fcd5352b19e18a78c52f3d862fac))
* add wake-up effect on first join of the day (wakeup) ([#97](https://github.com/damienmillet/rpumpkin/issues/97)) ([9c01749](https://github.com/damienmillet/rpumpkin/commit/9c01749310bf3888c046485100dad2df3a82e057))
* add Zeus storm RP sanction (storm) — port of the orage Skript script ([#100](https://github.com/damienmillet/rpumpkin/issues/100)) ([4c17c15](https://github.com/damienmillet/rpumpkin/commit/4c17c157acc6b72f5ba5047bacd73d67d019eec0)), refs [#99](https://github.com/damienmillet/rpumpkin/issues/99)

## [0.5.0](https://github.com/damienmillet/rpumpkin/compare/v0.4.0...v0.5.0) (2026-12-29)


### Features

* runtime configuration with admin commands, no restart needed ([#94](https://github.com/damienmillet/rpumpkin/issues/94)) ([96ae1df](https://github.com/damienmillet/rpumpkin/commit/96ae1df11cdd5ccd693c896da030fade1518ddd3))

## [0.4.0](https://github.com/damienmillet/rpumpkin/compare/v0.3.2...v0.4.0) (2026-12-29)


### Features

* add configurable plant growth delay (growth_delay) ([#91](https://github.com/damienmillet/rpumpkin/issues/91)) ([063c63e](https://github.com/damienmillet/rpumpkin/commit/063c63ef13aeaf161ad4db52fff7ad1c37045f5e))

## [0.3.2](https://github.com/damienmillet/rpumpkin/compare/v0.3.1...v0.3.2) (2026-12-29)


### CI

* upload market media only when market/ changed since previous tag ([#88](https://github.com/damienmillet/rpumpkin/issues/88)) ([982a705](https://github.com/damienmillet/rpumpkin/commit/982a7059de5386cf5a3c39497771280176551100))

## [0.3.1](https://github.com/damienmillet/rpumpkin/compare/v0.3.0...v0.3.1) (2026-12-29)


### CI

* update actions, optimize builds and add timeouts ([#85](https://github.com/damienmillet/rpumpkin/issues/85)) ([480178d](https://github.com/damienmillet/rpumpkin/commit/480178d5852ccbb6026c4ff263c12bcd480df62e))

## [0.3.0](https://github.com/damienmillet/rpumpkin/compare/v0.2.9...v0.3.0) (2026-12-28)


### Features

* add experimental falling block physics prototype (disabled by default) ([#81](https://github.com/damienmillet/rpumpkin/issues/81)) ([791e50f](https://github.com/damienmillet/rpumpkin/commit/791e50f6d0f55e72d402b85431c585d438acf9c3))

## [0.2.9](https://github.com/damienmillet/rpumpkin/compare/v0.2.8...v0.2.9) (2026-12-26)


### CI

* fix release workflow, auto-label in CI, and gate release-please on CI success ([#75](https://github.com/damienmillet/rpumpkin/issues/75)) ([ca50e82](https://github.com/damienmillet/rpumpkin/commit/ca50e82fa9ce522bdb6b9120fbc99a779d2e3642))
* remove check-ci-success gate from release-please ([#76](https://github.com/damienmillet/rpumpkin/issues/76)) ([fae99a8](https://github.com/damienmillet/rpumpkin/commit/fae99a87ecc09a4ee50a41ee4ef1058d389bd3a8))


### Miscellaneous

* update Pumpkin dependency to 0.3.1+26.4.1-26.70 ([#79](https://github.com/damienmillet/rpumpkin/issues/79)) ([e5a0a28](https://github.com/damienmillet/rpumpkin/commit/e5a0a2878ef70b18bfa3226d4d163c97583fe62c))

## [0.2.8](https://github.com/damienmillet/rpumpkin/compare/v0.2.7...v0.2.8) (2026-12-24)


### CI

* remove GitHub repository link from release workflow ([#69](https://github.com/damienmillet/rpumpkin/issues/69)) ([09e4d0e](https://github.com/damienmillet/rpumpkin/commit/09e4d0ec39c63ecf73528161fe063fdff02f86b3))

## [0.2.7](https://github.com/damienmillet/rpumpkin/compare/v0.2.6...v0.2.7) (2026-12-24)


### CI

* auto-label PRs from conventional commit title prefix ([#71](https://github.com/damienmillet/rpumpkin/issues/71)) ([b0ff655](https://github.com/damienmillet/rpumpkin/commit/b0ff655e0b05c6cbf957867cb8e0d66d6cf247a4))

## [0.2.6](https://github.com/damienmillet/rpumpkin/compare/v0.2.5...v0.2.6) (2026-12-24)


### CI

* fix release pipeline stall after auto-merged Release PRs ([#66](https://github.com/damienmillet/rpumpkin/issues/66)) ([9b0ba72](https://github.com/damienmillet/rpumpkin/commit/9b0ba72df9827813ac2e8e35a00bb6a87909c001))

## [0.2.5](https://github.com/damienmillet/rpumpkin/compare/v0.2.4...v0.2.5) (2026-12-24)


### CI

* add RPumpkin logo as Market icon and screenshot ([#63](https://github.com/damienmillet/rpumpkin/issues/63)) ([348236a](https://github.com/damienmillet/rpumpkin/commit/348236a494180b2273f8887c905dec40eea64dde))

## [0.2.4](https://github.com/damienmillet/rpumpkin/compare/v0.2.3...v0.2.4) (2026-12-24)


### CI

* use a valid Market category in release workflow ([#60](https://github.com/damienmillet/rpumpkin/issues/60)) ([9ffbb57](https://github.com/damienmillet/rpumpkin/commit/9ffbb577cad6906ce5a6eeadbb708eefb3af9be5))

## [0.2.3](https://github.com/damienmillet/rpumpkin/compare/v0.2.2...v0.2.3) (2026-12-24)


### Documentation

* enrich published Market listing descriptions ([#57](https://github.com/damienmillet/rpumpkin/issues/57)) ([f738a5a](https://github.com/damienmillet/rpumpkin/commit/f738a5a89a911d9dd81d5a9ab4572953460d5e42))


### CI

* use all pumpkinmc-market-action features in release workflow ([#55](https://github.com/damienmillet/rpumpkin/issues/55)) ([cf0b9db](https://github.com/damienmillet/rpumpkin/commit/cf0b9db8172e182ec718376ec92f14f321b04911))

## [0.2.2](https://github.com/damienmillet/rpumpkin/compare/v0.2.1...v0.2.2) (2026-12-24)


### Bug Fixes

* automate Release Please publication ([#48](https://github.com/damienmillet/rpumpkin/issues/48)) ([136da12](https://github.com/damienmillet/rpumpkin/commit/136da12bb86164b176e5bc79a6800ed6c07be868))
* disable component prefix in release tags ([#50](https://github.com/damienmillet/rpumpkin/issues/50)) ([d66b9dd](https://github.com/damienmillet/rpumpkin/commit/d66b9dd2492eeb3096fb4ba7dd245410c5c326ce))


### CI

* use pumpkinmc-market-action for Market publication ([#52](https://github.com/damienmillet/rpumpkin/issues/52)) ([c61f7ba](https://github.com/damienmillet/rpumpkin/commit/c61f7ba71efa90105ea961278286123179b31e43))

## [0.2.1](https://github.com/damienmillet/rpumpkin/compare/rpumpkin-v0.2.0...rpumpkin-v0.2.1) (2026-12-23)


### CI

* fix duplicate GitHub releases — make release.yml the single release creator ([#43](https://github.com/damienmillet/rpumpkin/issues/43)) ([5d31c0e](https://github.com/damienmillet/rpumpkin/commit/5d31c0e0df763ec0691cb45f47146e88e4b37a13))


### Miscellaneous

* align license metadata on MIT ([#46](https://github.com/damienmillet/rpumpkin/issues/46)) ([4b97da2](https://github.com/damienmillet/rpumpkin/commit/4b97da2bb5c6f0a0f0052b6e0dd24a6876117caa))

## [0.2.0](https://github.com/damienmillet/rpumpkin/compare/rpumpkin-v0.1.0...rpumpkin-v0.2.0) (2026-12-23)


### Features

* migrate to Pumpkin 0.3.0+26.4-26.70 (API v0.2, WASI 0.3) ([#27](https://github.com/damienmillet/rpumpkin/issues/27)) ([328bb05](https://github.com/damienmillet/rpumpkin/commit/328bb05fd7705879e58f2b27e814255227c53a8f)), refs [#26](https://github.com/damienmillet/rpumpkin/issues/26)
* replace manual version workflow with release-please ([#20](https://github.com/damienmillet/rpumpkin/issues/20)) ([0ec8ff4](https://github.com/damienmillet/rpumpkin/commit/0ec8ff4d47bc8047c0749aab66bbc9f477b88ae4))
* translate codebase to English and add native i18n system ([#29](https://github.com/damienmillet/rpumpkin/issues/29)) ([c570bbe](https://github.com/damienmillet/rpumpkin/commit/c570bbe625017c9c621caabbe0db16b75588862a)), refs [#28](https://github.com/damienmillet/rpumpkin/issues/28)


### Refactoring

* remove backward compatibility for French identifiers ([#31](https://github.com/damienmillet/rpumpkin/issues/31)) ([8063dda](https://github.com/damienmillet/rpumpkin/commit/8063ddae703931081a62a7b00caaa10fd4fd56fd))


### Documentation

* sync README with actual plugin behavior ([#25](https://github.com/damienmillet/rpumpkin/issues/25)) ([059d1f3](https://github.com/damienmillet/rpumpkin/commit/059d1f354219fdbd720320bab84850d6bee0d929))


### CI

* add i18n key-parity check between lang/en.json and lang/fr.json ([#32](https://github.com/damienmillet/rpumpkin/issues/32)) ([e2c8459](https://github.com/damienmillet/rpumpkin/commit/e2c84593a0fb4655bf5a04a2c53dc147b31ac846))
* bump release-please-action from v4 to v5.0.4 ([#40](https://github.com/damienmillet/rpumpkin/issues/40)) ([dd1bcae](https://github.com/damienmillet/rpumpkin/commit/dd1bcae583b42b286985610163f6b2871ef7498f))
* chain release-please releases to the release workflow ([#34](https://github.com/damienmillet/rpumpkin/issues/34)) ([9c84c36](https://github.com/damienmillet/rpumpkin/commit/9c84c36f34d530d0273fc78362969dba68edcc10))
* run pull requests only with concurrency ([#22](https://github.com/damienmillet/rpumpkin/issues/22)) ([2879146](https://github.com/damienmillet/rpumpkin/commit/28791466e1de32c90d2974cdd678e0affa5b99f1))
* skip release-please PRs in CI and gate Release Please on merged PRs ([#38](https://github.com/damienmillet/rpumpkin/issues/38)) ([65862ca](https://github.com/damienmillet/rpumpkin/commit/65862ca11b60f6fde478345534fc38228b4dae36))


### Miscellaneous

* release 0.1.0 ([#23](https://github.com/damienmillet/rpumpkin/issues/23)) ([ef6fde9](https://github.com/damienmillet/rpumpkin/commit/ef6fde90d25b134bd349835f8b068b9798370faf))
* replace PR template type checkboxes with label instructions ([#36](https://github.com/damienmillet/rpumpkin/issues/36)) ([507deca](https://github.com/damienmillet/rpumpkin/commit/507deca0a0f5b054293a7192538fa904c2533147))

## [0.1.0](https://github.com/damienmillet/rpumpkin/compare/rpumpkin-v0.0.4...rpumpkin-v0.1.0) (2026-12-21)


### Features

* replace manual version workflow with release-please ([#20](https://github.com/damienmillet/rpumpkin/issues/20)) ([0ec8ff4](https://github.com/damienmillet/rpumpkin/commit/0ec8ff4d47bc8047c0749aab66bbc9f477b88ae4))


### CI

* run pull requests only with concurrency ([#22](https://github.com/damienmillet/rpumpkin/issues/22)) ([2879146](https://github.com/damienmillet/rpumpkin/commit/28791466e1de32c90d2974cdd678e0affa5b99f1))

## [v0.0.4] - 2026-11-24

- Version 0.0.4 (#14)
- Compatibilité Pumpkin 0.2.2 : chargeable sur 0.2.1+26.3-26.51 et 0.2.2+26.3-26.60 (#13)
- Alias de commandes configurables (aliases.json + commande admin /alias) (#12)
- Nametags visibles uniquement avec une ligne de vue dégagée (équivalent VisTag) (#10)

## [v0.0.3] - 2026-10-25

- Correction des nœuds de permission (namespace du plugin avec deux-points) (#9)

## [v0.0.2] - 2026-10-25

- Compatibilité Pumpkin 0.2.1 avec le dernier serveur (#7, #8)
- README traduit en anglais (#6)

## [v0.0.1] - 2026-10-24

- CI, release GitHub et publication Pumpkin Market (#5)
- Livres configurables côté serveur et activation/désactivation des fonctionnalités via config.json (#4)
- Module metier-skins : tenues de métier avec la tête du joueur préservée (#3)
- Fonctionnalités RolePlay : fiches personnage, chat RP, commandes roll/me/do/hrp (#2)
