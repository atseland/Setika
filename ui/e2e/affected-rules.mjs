// Stitabellen til `pnpm -C ui affected` (ui/e2e/affected.mjs). Ren data og ren funksjon, uten git og
// uten bivirkninger ved import, så ui/unit/affected-rules.test.mjs kan lese den.
// Stier er relative til repoet. Hver ui/e2e/*.test.mjs må stå i en regel, i FALLBACKS eller i
// NOT_ROUTED; enhetstesten feiler ellers (F6: en e2e-fil skal ikke være stille uoppnåelig).

/** [sti-regex, mellomromsskilt liste over e2e-filer uten `.test.mjs`]. Alle treff gjelder. */
export const rules = [
  [
    /commands|autocomplete|komponist|mathfield/i,
    "autocomplete inntasting mattefelt input-language",
  ],
  // Resten av mattefeltets komponenter (feilmeldingen under feltet, desimalfeltet, skjermtastaturet, #100).
  [/^ui\/src\/components\/math\//, "mattefelt inntasting cas numbers"],
  // Tastene, parentesene og MathLive-oppsettet i CAS-feltet.
  [/^ui\/src\/cas\//, "mattefelt inntasting autocomplete klikk-svar"],
  [/regress|regresjon|\/fit\.rs/i, "regresjon sheet"],
  [/sheet|table|spreadsheet/i, "sheet"],
  [/calculator|number|rounding|result\.rs/i, "cas numbers"],
  [/\/format\.rs$/, "cas numbers sheet probability"],
  [/space|3d|render\/camera\.rs/i, "space space-ticks conics to-flater"],
  [/settings|prefs|axisnames/i, "settings language error-language"],
  // Hypotesetest og de andre sannsynlighetsradene (E126).
  [/probability|\/hypothesis\.rs$/i, "probability"],
  [/document|history|session|files/i, "files document-state tasks"],
  [/CloseDialog|CloseOffer|cas\/drafts/, "app document-state python-save"],
  [/^crates\/setika-doc\//, "files document-state"],
  [/exam|shell|aboutdialog|shared\/feedback/i, "shell"],
  [/a11y|aria|styles|design\/.*css/i, "a11y a11y-axe"],
  [
    /casrow|cas_row|\/cas\.|\/cas\/|caspanel|cascontroller/i,
    "cas cas-rows cas-row-sliders pupil-ux cas-review",
  ],
  // Glidere, omskrevne rader og objektene de lager.
  [/^crates\/setika-api\/src\/cas\/rows\//, "app"],
  // Klikk på svar (D342): delene av svaret, flatene i formelen, klikk og tastatur.
  [
    /cas\/parts\.rs$|^crates\/setika-api\/src\/result\.rs$|answerPick|answerMarks|answer-pick\.css|mathBreak|common\/Formula|ResultLines|CasController|cas\/keyboard|TextAnswer|AnswerParts|AnswerSheet/,
    "klikk-svar",
  ],
  // Hurtigtastene i Fil-menyen, Hjem, Python og svarene.
  // Langt trykk åpner menyen i CAS-radene og i regnearket.
  [/^ui\/src\/shared\/longPress\.ts$/, "cas-rows sheet"],
  // Flater som plasseres etter et mål, også når webappen forstørrer siden.
  [/^ui\/src\/shared\/(zoom|tips)\.ts$/, "autocomplete layout-ux sheet cas-subtasks"],
  [/LetterList/, "cas-subtasks klikk-svar"],
  [/^ui\/src\/shared\/shortcuts\.ts$/, "app files tasks python-files tekstsvar"],
  // Deler som ikke lar seg laste, og grensesnittet som stopper (F12).
  [
    /LoadGuard|RetryMessage|shared\/(crash|alive)\.ts$|^ui\/src\/index\.tsx$|cas\/mathlive\.ts$|app\/Workspace\.|SettingsDialogs|python\/runner/,
    "lastefeil",
  ],
  // Merknadene til `Løs` (søk, tilnærming, vilkår).
  [/^crates\/setika-api\/src\/solve_note\.rs$/, "cas cas-rows"],
  // Fokus ved oppstart og ved nytt eller åpnet dokument (E103).
  [/CasController|CasComposer|^ui\/src\/App\./, "oppstart-fokus"],
  [/selection|marking/i, "cas-merking"],
  [/geo\/src|tools|geometry|polygon_sides/i, "cas-tools geometry-dynamics"],
  // Definisjonsmengden som følger med inn i uttrykk og arealfunksjoner (#150, #152).
  [/^crates\/setika-geo\/src\/symbolic\/|definisjonsmengde/, "definisjonsmengde"],
  [/i18n|language/i, "language error-language"],
  [/graph|curve|draw/i, "graph-search"],
  [/generated\/|harness\.mjs|contract\.rs|tests\/contract\//i, "autocomplete"],
  // De felles DTO-ene (E109): tegnelista og utsnittet, CAS-rader og svar, objekter, verktøyklikk,
  // dokumenttilstanden og kalkulatoren. `generated/dto.ts` skrives fra dem og følger med.
  [
    /^crates\/setika-api\/src\/dto\.rs$|^ui\/src\/generated\/dto\.ts$/,
    "cas cas-rows klikk-svar graph-search cas-tools document-state numbers",
  ],
  [/^crates\/setika-(cas|expr|num)\//, "cas numbers"],
  // Gruppemappene i setika-api (mod.rs er bare modullister).
  [/^crates\/setika-api\/src\/render\/mod\.rs$/, "graph-search conics space"],
  // Eksporten til tekst, bilde, CSV og Markdown, og navnene på punktene i figuren (#206).
  [
    /^crates\/setika-(api\/src\/render|doc\/src)\/export\.rs$/,
    "settings layout-ux geometry-dynamics",
  ],
  [/^crates\/setika-api\/src\/templates\.rs$/, "geometry-dynamics"],
  [/^crates\/setika-api\/src\/render\/labels\.rs$/, "graph-search geometry-dynamics space"],
  // Kommandoruten: alle kommandoer går gjennom `rpc.rs`.
  [/^crates\/setika-api\/src\/rpc\.rs$/, "autocomplete space settings vis-alt"],
  [/^crates\/setika-api\/src\/storage\/(mod|host)\.rs$/, "files document-state"],
  // Webappens dialoger (tilbud ved lukking, gjenoppretting etter krasj) og transportlaget som bærer dem.
  [
    /components\/app\/(TabRecovery|CloseOffer)Dialog|^ui\/src\/backend\/transport\.ts$/,
    "app files",
  ],
  // Dialogrammen, og gjenopprettingen med bekreftelsen av forkasting.
  [/components\/app\/(Recovery|Rescue)Dialog|ConfirmDiscard/, "app"],
  [/components\/common\/Dialog\.tsx$/, "app layout-ux settings"],
  [/^crates\/setika-api\/src\/panels\/mod\.rs$/, "sheet regresjon"],
  [/^crates\/setika-api\/src\/assignments\/(mod|tasks)\.rs$/, "tasks besvarelse shell"],
  [/^crates\/setika-api\/src\/assignments\/(figure_points|answer_images)\.rs$/, "besvarelse"],
  [/^crates\/setika-api\/src\/assignments\/subtasks\.rs$/, "cas-subtasks besvarelse"],
  [
    /^ui\/src\/(App\.|state\/(index|layout|content|held|snapshot|change|drag|animation|recovery|fail)\.|components\/app\/Workspace\.)/,
    "app layout-ux",
  ],

  // Smal skjerm (D405) og verktøylinja, som måler hvilken form den får plass til.
  [
    /^ui\/src\/state\/viewport\.ts$|components\/toolbar\/|styles\/(shell|verktoy)\.css$/,
    "layout-ux cas-tools",
  ],

  // Svar, deloppgaver og levering (docs/besvarelse.md).
  [
    /answers?\.(ts|rs|css)$|AdjustFigure|AnswerSheet|TextAnswer|AnswerParts|answerText|text-answer\.css|ProtocolPanel|\/protocol\.rs$/,
    "besvarelse tekstsvar cas-subtasks",
  ],
  [
    /delivery|Delivery|SettingsPrint|AnswerParts|answers\/(header|paginate|bands|fit)/,
    "besvarelse besvarelse-pdf python-deloppgave",
  ],
  // Beskjeden om nye objekter utenfor utsnittet (D385).
  [
    /render\/outside\.rs|state\/(outside|snapshot)\.ts|OutsideNotice|GraphicsView|graphics\/content/,
    "utenfor-utsnittet",
  ],
  // Sletting med angre, piltaster i figuren, hva statistikken åpner med og funksjoner uten graf.
  [
    /^crates\/setika-api\/src\/flow\.rs$/,
    "cas-rows document-state sheet regresjon graph-search ytelse",
  ],
  // Rutenettet, aksene og tallmerkingen, og tegnelisten som SVG (besvarelsen, PDF og eksport).
  [/^crates\/setika-api\/src\/render\/grid\.rs$/, "settings strekk-akser graph-search"],
  [
    /^crates\/setika-api\/src\/render\/(svg|raster)\.rs$/,
    "settings besvarelse besvarelse-pdf cas-row-sliders layout-ux",
  ],
  // Navn, definisjon og stil i Egenskaper.
  [/^crates\/setika-api\/src\/props\.rs$/, "layout-ux geometry-dynamics space conics settings"],
  // Skraverte områder (ulikheter, integraler).
  [/^crates\/setika-api\/src\/render\/region\.rs$/, "graph-search conics"],
  // Kallene til motoren som grensesnittet deler (rader, objekter, dokumentet og visningene).
  [/^ui\/src\/backend\/api\.ts$/, "cas cas-rows cas-tools document-state graph-search ytelse"],
  // «Vis alt», rammen om objekter og zoom i grafikkvinduet.
  [
    /view_fit|ViewCorner|GraphicsView|graph\/frame\.rs|graphics\/camera|common\/Icon/,
    "vis-alt besvarelse",
  ],
  // Akser som strekkes hver for seg og «1:1» (B25).
  [/graphics\/(pointer|camera)|canvasGestures|state\/prefs|strekk-akser/, "strekk-akser"],
  // Flatene, bevegelser og vindusfokus.
  [/viewstate|^ui\/src\/(graphics|space)\//, "to-flater"],
  [/canvasGestures|\/pointer\.ts$|\/orbit\.ts$|pointDrag/, "touch ytelse"],
  [/sliders?\.ts$|Slider/i, "ytelse"],
  [/windowFocus/, "vindusbytte"],
  // Lister, vektorer, matriser, differensiallikninger, kjeglesnitt og egne verktøy.
  [/listChanges|snapshot/, "list-changes"],
  [/\/lists?\.(ts|rs)$|vector/i, "lists-vectors"],
  [/\/(ode|matrix)(\/|\.rs$)|cas_matrix|\/ode\.rs$/, "ode"],
  [/conic/i, "conics"],
  [/customTool|CustomTool|custom-tools/, "custom-tools"],
  [/cas-?subtask|SubtaskMark/i, "cas-subtasks"],
  // Delt utkast (besvarelse og topptekst) og delt popup (menyene).
  [/^ui\/src\/answers\/draft\.ts$/, "besvarelse cas-subtasks"],
  [
    /^ui\/src\/shared\/popup\.ts$|ContextMenu|ViewMenu|FileMenu/,
    "python-view python-files files a11y",
  ],
  // Brukerhjelpen (docs/hjelp.md): sidene, eksporten, panelet og lenken fra kommandohjelpen.
  [
    /^hjelp\/|HelpPanel|CommandHelpDialog|^ui\/src\/guide\/|guide\.css|scripts\/hjelp\.mjs|generated\/hjelp\.json|commands_help/,
    "hjelp",
  ],
];

/**
 * Stier der den ekte appen (`pnpm -C ui e2e:app`, ui/e2e-app/) bør kjøres: skallet i src-tauri/, de
 * ekte app-testene selv, 3D/WebGL, og alt som endrer et CAS-svar eller en melding, fordi
 * ui/e2e-app/ sjekker svar og meldingstekster (cas3 endret en løsningsmerknad som
 * `gjennomgang.test.mjs` leser, uten at `affected` sa fra).
 */
export const APP_PATHS = [
  /^src-tauri\//,
  /^ui\/e2e-app\/(?!linux\/|windows\/)/,
  // Menyen og tastene WebView-en har selv finnes bare i den ekte appen.
  /^ui\/src\/shared\/nativeMenu\.ts$/,
  // Motorene bak CAS-radenes svar. setika-geo gir svar på mange måter (lister, `symbolic/`, mål,
  // konstruksjoner og vinkler i radene), så hele crates sin `src/` er med.
  /^crates\/setika-(cas|expr|num|geo)\/src\//,
  /^crates\/setika-api\/src\/(cas\/|commands\.rs$|object\.rs$|solve_note\.rs$|result\.rs$|format\.rs$)/,
  /^ui\/src\/i18n\/(errors\/)?(nb|nn|en)\.json$/,
  /^crates\/setika-space\/|^crates\/setika-api\/src\/render\/space|^ui\/src\/space\//,
];

/** Den ekte appen på Linux og Windows kjøres med egne skript (docs/linux-test.md, docs/windows-test.md). */
export const APP_ELSEWHERE = {
  "ui/e2e-app/linux/": "sh ui/e2e-app/linux/kjor.sh",
  "ui/e2e-app/windows/": "sh ui/e2e-app/windows/kjor.sh <run-id> (krever pushet gren)",
};

/** Rust-tester og -eksempler: dekkes av `cargo nextest`, ingen e2e. */
export const RUST_ONLY = /^crates\/[^/]+\/(tests|examples|benches)\//;

/** Kommandoen for den ekte appen, når en av stiene krever den. */
export function appRun(paths) {
  const lines = new Set();
  for (const path of paths) {
    if (APP_PATHS.some((re) => re.test(path))) lines.add("pnpm -C ui e2e:app");
    for (const [prefix, line] of Object.entries(APP_ELSEWHERE))
      if (path.startsWith(prefix)) lines.add(line);
  }
  return [...lines];
}

/** Python, fint kartlagt per område (ui/src/python/, Python*-komponenter, pythonX.ts).
 * Treffer en Python-sti ingen av disse, gir PYTHON_FALLBACK hele settet. */
export const pythonRules = [
  [
    /python\/(sandbox|worker|shared|protocol|runner)|sandbox_probe|e2e_server|^ui\/src\/csp/i,
    "python-sandbox python-runtime python-fallback",
  ],
  [/python\/(runner|worker|protocol|consoleModel|store)|skolepy\.py/, "python-runtime python-ui"],
  [
    /python\/store|PythonFileMenu|PythonPanel|pythonSettings|python_to_graphics/,
    "python-save python-files python-deloppgave",
  ],
  [
    /pythonImports|pythonModules|python\/(runner|worker)|PythonErrorCard|pythonErrors/,
    "python-packages",
  ],
  [/turtle|PythonTurtle/i, "python-turtle"],
  [
    /PythonFigure|skolepy_mpl|sheetImage|PythonSendDialog|python\/figureText|python_to_graphics/,
    "python-graphics python-view python-lettlest",
  ],
  [/readableFigure|figureText|lettlest/i, "python-lettlest python-a11y"],
  [/pythonHelp|pythonCompletion|PythonEditor/, "python-help python-help-f1 python-members"],
  [/pythonMembers|pythonCompletion/, "python-members python-ui"],
  [/python\/announcer|PythonConsole|PythonRunStrip|python\.css/, "python-a11y python-ui"],
  [/PythonViewMenu|PythonSplitter|pythonLint|PythonRunStrip|PythonFigureActions/, "python-view"],
  [/PythonPanel|PythonConsole|PythonEditor/, "python-ui python-runtime"],
];

/** Alle Python-testene: en Python-sti uten spesifikk regel i `rules` gir hele settet. */
export const PYTHON_FALLBACK =
  "python-a11y python-deloppgave python-fallback python-files python-graphics python-help-f1 python-help python-lettlest python-members python-packages python-runtime python-sandbox python-save python-turtle python-ui python-view";
const PYTHON_PATH = /python/i;

/** E2e-filer uten stiregel, med grunn. Enhetstesten godtar bare disse. */
export const NOT_ROUTED = {
  // Webappen kjøres av WEB_ONLY-grenen i affected.mjs (`pnpm -C ui e2e:web e2e/web.test.mjs`).
  web: "dekket av WEB_ONLY/WEB_TOO i affected.mjs",
  "web-lagring": "dekket av WEB_ONLY/WEB_TOO i affected.mjs (lagring per fane i webappen)",
  "web-pyodide": "dekket av WEB_ONLY/WEB_TOO i affected.mjs (forhåndshenting av Pyodide)",
  "web-domene": "dekket av WEB_ONLY/WEB_TOO i affected.mjs (ingen forespørsler ut av domenet, KR3)",
  "web-profil":
    "dekket av WEB_ONLY/WEB_TOO i affected.mjs (eksamensprofil i webappen, KR1, KR10, KR11)",
  "a11y-web":
    "dekket av WEB_ONLY/WEB_TOO i affected.mjs (universell utforming i eksamensprofilen og gjenopprettingen, KR7)",
  "web-tao": "dekket av WEB_ONLY/WEB_TOO i affected.mjs (Setika i en QTI-oppgave med ?tao=1, KR15)",
};

/** Navn (uten e2e/ og .test.mjs) som en endret sti gir. Tom liste betyr «mangler regel». */
export function testsFor(path) {
  // En endret testfil gir seg selv, ikke filene stien ellers ligner på.
  const own = /^ui\/e2e\/(.+)\.test\.mjs$/.exec(path)?.[1];
  if (own) return own in NOT_ROUTED ? [] : [own];
  const names = new Set();
  let python = false;
  for (const [re, list] of rules) {
    if (re.test(path)) for (const name of list.split(" ")) names.add(name);
  }
  for (const [re, list] of pythonRules) {
    if (!re.test(path)) continue;
    python = true;
    for (const name of list.split(" ")) names.add(name);
  }
  if (PYTHON_PATH.test(path) && !python)
    for (const name of PYTHON_FALLBACK.split(" ")) names.add(name);
  return [...names];
}

/** Alle navn som reglene kan gi (også fallbacken). */
export function routedNames() {
  const names = new Set(PYTHON_FALLBACK.split(" "));
  for (const [, list] of [...rules, ...pythonRules])
    for (const name of list.split(" ")) names.add(name);
  return names;
}
