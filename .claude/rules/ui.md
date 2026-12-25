---
paths:
  - "ui/**"
  - ".nvmrc"
---

# UI (SvelteKit / Svelte 5 / Tailwind)

## Règles
- Types du contrat exclusivement depuis `#lib/generated/index.js` ; ne jamais les redéfinir à la main ni éditer `ui/src/lib/generated/`.
- Svelte 5 runes uniquement (`$state`, `$derived`, `$props`, `$effect` avec parcimonie) ; aucune syntaxe Svelte 4.
- WCAG 2.2 AA : HTML sémantique, contraste, navigation clavier complète (y compris la réorganisation de l'accueil), focus visible, libellés. Objectif Lighthouse ≥ 90 Accessibilité et Bonnes pratiques.
- Interface en français ; états vide, chargement et erreur toujours traités (ex. « Aucun appareil connecté », perte de WebSocket avec reconnexion).
- Avant de rendre la main : `pnpm lint`, `pnpm check`, `pnpm test`, `pnpm build` (et `pnpm test:e2e` si l'UI a changé) — via `corepack pnpm -C ui …` ou `make lint-ui test-ui ui-build`.

## Pièges
- SvelteKit 3 n'a plus l'alias `$lib` : imports par les sous-chemins `#lib/*`. `ui/src/lib/generated/` est exclu de Prettier et ESLint.
- Polices : `@font-face` de `routes/layout.css` pointe par chemin relatif vers les fichiers `latin` de `@fontsource-variable/*` (un `@import` du paquet embarquerait tous les alphabets).
- `pnpm test:e2e` : le `webServer` de Playwright construit puis sert l'UI (il démarre avant `globalSetup`, d'où le build ici), `globalSetup` compile le gestionnaire, chaque test « demo » en lance un ; le projet « sans-gestionnaire » sert le build sur `127.0.0.1:4173` avec proxy vers 7878 : rien ne doit tourner sur 7878. Lighthouse audite `--demo` sur 7881.
- Un `<input type="file">` ne donne jamais le chemin d'un fichier, d'où le sélecteur natif (`/api/file-chooser`).
- `adapter-static` : `fallback: '200.html'` (avec `index.html`, la page racine prérendue serait écrasée).
- pnpm 12 ignore `engine-strict` dans `.npmrc` : le réglage est dans `pnpm-workspace.yaml` (`engineStrict: true`).
- `$state.snapshot` sur un type contenant `JsonValue` (récursif) : « Type instantiation is excessively deep » → `cloneJson` (`#lib/deck/json.js`).
- Annonces vocales : un message identique au précédent n'est pas relu par un lecteur d'écran (`announce()` de `DeckEditor` vide la région puis la remplit). `aria-current="true"` marque la tuile (touche, molette, bande) dont les détails sont ouverts : choix assumé, pas `aria-pressed`. Le conteneur `role="alert"` de `Notices` reste dans le DOM même vide (`empty:hidden`) : fiable, à garder.
- Largeur : les tuiles de touches se réduisent (`w-full max-w-24`, colonnes `minmax(0, 1fr)`), l'interface est faite pour ordinateur seulement (1024 px au minimum, `min-w-[64rem]` de `AppShell`), le test e2e vérifie l'absence de défilement horizontal à 1024 px ; textes d'information en `text-sm` au moins.
- Texte sous la grille de touches : le corps de l'appareil est en `w-fit`, un paragraphe long en fixerait la largeur → `w-0 min-w-full` (suit la grille, revient à la ligne). Un test de composant ne mesure la mise en page qu'avec `import '../../routes/layout.css'` (sinon Tailwind est absent).
- `StripPreview.svelte` recopie les palettes de `render/strip.rs` : le test Rust `the_ui_preview_uses_the_palettes_of_the_strip` échoue si elles divergent (la mise en page, elle, reste à tenir à la main).
- Identifiants DOM : `$props.id()`, jamais d'id en dur dans un composant.
- Bouton qui devient inactif sous le focus (déplacer en bout de liste) : `aria-disabled` + action ignorée, pas `disabled` (le focus tomberait sur `body`).
- Fixture Playwright : le premier paramètre doit être déstructuré ; `({}, use)` est refusé par ESLint (`no-empty-pattern`) → dépendre d'une fixture utilisée (`browserName`…).
- Erreurs du gestionnaire : texte français + détail anglais dans `<span lang="en">` (`Problem`).
- Bouton dont le texte visible inclut une description (sélecteur de modules) : ne pas restreindre son nom accessible au seul titre (`aria-labelledby`) — WCAG 2.5.3 « Label in Name », signalé par axe.
- Tests de composants : `*.browser.spec.ts` (projet Vitest `components`, Chromium de Playwright) ; `render` de `vitest-browser-svelte` 3 est asynchrone (`await`), noms accessibles et `toHaveTextContent` comparés en entier → regex (`^…`) pour un début, `getByText(/…/)` pour un motif au milieu ; les `<img>` décoratives (`alt=""`) se lisent par `document.querySelectorAll`.
- `@vitest/*` exige exactement la version de `vitest` (groupe Dependabot `vitest`).
- Navigation : une page = une route (`ui/src/routes/**/+page.svelte`, fines : elles lisent `getManager()` de `#lib/deck/manager-context.js`). `AppShell` porte barre latérale, fil d'Ariane et bannière ; la page est dans un `<fieldset disabled>` quand elle n'est pas utilisable (jamais `inert`, qui la sort de l'arbre d'accessibilité). Un lien passe par `resolve()` de `$app/paths` (règle ESLint `no-navigation-without-resolve`) : pour un appareil, `deviceHref` de `nav-model.ts` (typé `ResolvedPathname`, ce que la règle reconnaît). Appareils distingués par `?appareil=` ; `data-sveltekit-preload-data="off"` sur les liens d'appareil (le casque ouvre sa liaison à l'affichage de sa page).
- Tests de pages : `ManagerHarness.svelte` fournit le contexte ; `AppShell` n'a pas de test de composant (`$app/state`), il est couvert par les e2e. Le premier `role=status` de la page est l'indicateur de connexion de la barre du haut (les e2e s'y fient) ; la bannière verrouillé / connexion perdue est le second.
- Couleurs : `accent` = action, sélection, focus (teal) ; `brand` = marque seulement (bergamote, 1,9:1 sur fond clair : jamais en texte ni en bordure). Sur le corps sombre de l'appareil, `ring-device-ring` et non `ring-accent`.
