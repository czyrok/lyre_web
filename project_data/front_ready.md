---
next:
  slug: zod_to_proto
pinned_position: 3
title: Front Ready
image_url: front_ready.webp
start_date: 2026-06-04
tags:
  - short_name: NPM
  - short_name: TS
    long_name: TypeScript
  - short_name: S3
  - short_name: Angular
  - short_name: Astro
meta_keywords: |
  déploiement front, S3, bucket S3, CloudFront, OVH Object Storage, alternative à Vercel, site statique, SPA, rendu côté client, Cache-Control, versioning des assets, Angular, Astro, CLI, bibliothèque open source, open source, NPM, TypeScript, CI/CD
description: |
  Découvrez une bibliothèque open source qui configure et déploie automatiquement votre front sur un bucket S3 et CloudFront, compatible avec OVH. Elle lit la configuration d'Angular ou d'Astro pour déterminer l'entrypoint et la stratégie de cache des assets : la simplicité de Vercel, sans ses coûts.
links:
  - url: https://github.com/czfabrics/front-ready
    title: GitHub
    icon: GITHUB
  - url: https://www.npmjs.com/package/@czfabrics/front-ready
    title: Package
    icon: NPM
---

Je trouve l'écosystème **open source** remarquable et je souhaite moi-même participer à cet écosystème. Par ailleurs, j'ai eu besoin de développer des **outils** pour certains projets, par exemple la conversion [Zod vers Protobuf](/projects/zod_to_proto/).

Chaque développeur a connu le problème d'**héberger** un site web et la **complexité** qui y est attachée. Certains se tournent vers des plateformes de déploiement comme [Vercel](https://vercel.com) en s'**enfermant** dans leur environnement et d'autres vers de petits **VPS** en mode old school.

Moi, je fais un choix différent : utiliser les fonctionnalités des **buckets S3** et de **[CloudFront](https://aws.amazon.com/cloudfront/)** pour à la fois avoir la **facilité de déploiement** de Vercel sans les **coûts** associés pour des sites web rendus **côté client**.

L'objectif de ce projet est donc de **configurer automatiquement** un bucket S3 et d'y déployer votre front (c'est évidemment compatible avec les [buckets S3 OVH](https://www.ovhcloud.com/fr/public-cloud/object-storage/) 😎). La lib est **simple d'utilisation** car elle va lire les configurations de votre front et adapter le déploiement, notamment pour connaître l'**entrypoint** (souvent `index.html` pour les SPA) et déterminer la stratégie du **`Cache-Control`** pour optimiser le **versioning des assets** et accroître la **rapidité de chargement** du site après la 1re ouverture.

Présentement, la lib gère **[Angular](https://angular.dev)** et **[Astro](https://astro.build)**. La **prochaine étape** est d'ajouter des fronts compatibles (React, SolidJS, Svelte, etc.).
