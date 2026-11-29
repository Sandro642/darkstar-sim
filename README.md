# DARKSTAR — station sol d'essais en vol hypersoniques

Tu télépilotes un démonstrateur hypersonique (type SR-72 / Darkstar) depuis une station sol :
vision synthétique 3D, PFD complet, EICAS propulsion TBCC, carte du monde,
carte d'essais en vol, domaine de vol Mach/altitude.

## Installer
Télécharger `Darkstar-macos.zip` depuis la dernière [release](https://github.com/Sandro642/darkstar-sim/releases/latest),
le dézipper et glisser `Darkstar.app` dans Applications. L'app n'est pas notarisée : au premier lancement,
clic droit > Ouvrir (ou Réglages Système > Confidentialité > « Ouvrir quand même »).
Ensuite le jeu vérifie seul les nouvelles releases et se met à jour (bandeau en haut, ou instruction `MAJ`).
Mac Apple Silicon (arm64), macOS 11+.

## Lancer depuis les sources

    cd ~/Rust/projets/darkstar_sim
    cargo run --release                # départ piste 25 Palmdale, moteurs coupés
    cargo run --release -- autoland    # démo : autoland automatique à Edwards
    cargo run --release -- approche    # finale ILS 10 NM à Edwards (pilotage à la main)
    cargo run --release -- hyper       # croisière Mach 6.2 à 95 000 ft, scramjet allumé

## Pilotage par instructions (ENTRÉE ouvre la console)

    CAP 270 · ALT 90000 / FL350 · ASSIETTE 10 · MACH 6 · KEAS 300 · THR 80
    DEST KEDW (choisir la destination ; DEST seul = liste) · DIRECT KEDW · ATTERRIR KEDW (autoland) · DECOLLAGE 15000
    TURB START/STOP · INLET OPEN/CLOSE · RAM ARM/IGN/OFF · SCRAM ENABLE/IGN/OFF · H2 DUMP [OFF]
    TRAIN UP/DOWN · FREINS ON/OFF · AP ON/OFF · MANUEL · WARP 8 · AIDE

Autoland : ralliement de l'IAF à 15 NM (attente en orbite si l'avion arrive trop haut ou trop vite),
capture LOC puis G/S, remise des gaz automatique si l'approche n'est pas stabilisée, sortie du train à 9 NM,
Vapp 170 KEAS, arrondi, réduction des gaz, toucher, aérofreins, freinage auto, maintien sur l'axe.
Il faut que les turbines tournent (sous Mach 2.5 : `INLET OPEN` puis `TURB START`).

## Raccourcis
T turbines · I entrées d'air · Y stato · U scram · G train · B freins · S aérofreins
P AP · O auto-manette · N NAV · L ILS · X reprise en main manuelle
(flèches = manche, R/F = manette) · V carte plein écran · E accélération du temps · TAB aide

## Procédure TBCC
Turbines (M0–3.2, PC au-delà de 80 % de manette) → stato : armer à M≥2.0, allumer à M≥2.5
au-dessus du FL400, q 15–95 kPa → couper les turbines et fermer leurs entrées avant M3.2
→ scram : armer à M≥4.0, allumer à M≥4.8, q 25–90 kPa, AoA 0–7° → Mach 10.
Limites : q < 100 kPa, peau < 1250 °C, AoA scram < 8° (sinon UNSTART).

Tests de vol automatiques : `cargo test --release -- --nocapture`
Données carte : Natural Earth (domaine public).

## Écran PFD et télémesure
- PFD au format Darkstar : fenêtre SVS centrale (ciel ardoise, sol vert), EAS à gauche avec crochet de G,
  altitude GPS à droite avec sol hachuré, vario logarithmique, cap en bas, DIST vers la destination.
  Vision synthétique en couleurs réalistes (imagerie satellite).
- Panneau THERMIQUE : 22 thermocouples (peau, bords d'attaque, entrée d'air, CIT, EGT, parois de
  combustion stato/scram, tuyère, carburant, avionique, hydraulique, train, freins, batterie).
  Valeur bruitée, tendance °C/min, seuils caution/limite, historique de 2 min, pannes de capteur
  (circuit ouvert). Les dépassements remontent en CAUTION/WARNING.

## Modèle Darkstar
- Deux turbines à PC, statoréacteur (JP-7, 38 t) et scramjet à **hydrogène liquide** (réservoir séparé de 16 t,
  Isp élevé). `SCRAM ENABLE` pressurise le circuit H2 ; `H2 DUMP` vidange l'hydrogène en urgence.
- EICAS façon Darkstar : nacelles G/D (portes d'entrée d'air en degrés, GEN ON/OFF, RPM %, EGT et
  CIT en °F, flamme de PC), page carburant (FUEL FLOW en PPH, FUEL PRES en psi, CG %, réservoirs JP-7/H2).
- Le profil de test atteint Mach 10 vers T+32 min avec ~21 t de JP-7 et ~8,6 t de H2 restants (~19 min de croisière à Mach 10).

## Sons (synthétisés au démarrage, aucun fichier)
- Moteur : sifflement turbine (ralenti -> plein régime selon N2), grondement du jet, post-combustion
  crépitante, statoréacteur, scramjet, souffle aérodynamique (selon q). Chaque boucle suit l'état réel.
- Alarmes : carillon répétitif MASTER WARNING, chime CAUTION, sirène GPWS « PULL UP », vibreur de
  manche STALL, claquoir de survitesse (q), klaxon de train, arpège de
  déconnexion AP, détonation d'unstart scram, impact du toucher, bips d'instruction acceptée/refusée.
- ESPACE acquitte (coupe le carillon), J ou `SON OFF` / `SON ON` coupe ou rétablit le son.

## Interface (v1.1)
- Barre de statut : temps simulé, chrono d'essai, **TEMPS x1..x32** (clic pour changer), liaison, WARNING/CAUTION (clic = acquitter), son, aide.
- Écran Darkstar : PFD (tambours de vitesse/altitude, collines à l'horizon), volet carburant (débit PPH,
  pressions pompes 1-4, réservoirs, CG, bouton DUMP), volet HSI
  (rose des caps, route magenta, portée 10-640 NM).
- À droite : carte monde, onglets 4 MOTEURS / 5 THERMIQUE / 6 ESSAIS / 7 DOMAINE / 8 OVERRIDE / 9 CONSOLE, messages.

## Overrides
- `OVERRIDE MOTEUR ON` (ou interrupteur ENGINE OVERRIDE) : FADEC inhibé et **manette sans butée**. La limite
  est celle du moteur : la poussée sature (~137 %) quand le mélange devient stœchiométrique ; au-delà, le
  carburant en excès ne fait que chauffer et user les chambres. À 0 % : rupture, stato/scram perdus.
- `OVERRIDE FBW ON` : protections d'incidence et de facteur de charge inhibées (unstart, rupture possibles).
- `OVERRIDE OFF` réarme tout. `FUEL DUMP` / `H2 DUMP` : vidanges d'urgence.

## Onglet CONSOLE (v1.2.1) — 9e onglet à droite, bouton MENU du PFD, touche 9 ou instruction `MENU`
- **ENGINE/APU** : interrupteurs L ENG / R ENG (ON / OFF / MOTOR), boutons FADEC RESET (allumés en cas de
  défaut), START (STBY / RDY), STOP (RUN / OFF), ALERT START ENABLE (démarrage rapide 8 s).
  Turbines gauche et droite indépendantes ; un seul moteur = poussée dissymétrique (lacet) à compenser au YAW TRIM.
  En surchauffe (M>3.2) le FADEC coupe les turbines (FADEC RESET requis) ; sous ENGINE OVERRIDE elles sont détruites.
- **FLT CNTRL** : AIR DATA OVRD (au-delà de Mach 5.5 les sondes se dégradent : vitesse bruitée, drapeau ADC ;
  l'override passe en données inertielles INS), INITIATE BIT (test intégré, ON puis FAIL/OK), SYSTEM RESET
  (loi normale, trim centré, mémoire G), bouton YAW TRIM (clic gauche/droite ou molette).
- Instructions équivalentes : `START`, `STOP`, `ENG L ON|OFF|MOTOR`, `FADEC RESET [L|R]`, `ALERT START ON|OFF`,
  `AIR DATA OVRD ON|OFF`, `BIT`, `SYSTEM RESET`, `YAW TRIM -2.5`, `G RESET`.
- PFD : mémoire G MAX / G MIN atteints (repères ambre sur le crochet de G).
- Refroidissement : à 100 % de manette aucun capteur ne dépasse son seuil (EGT régulée ~800 °C,
  refroidissement régénératif H2 du scramjet, régulation thermique FADEC du nez vers 1100 °C).

## Train d'atterrissage
- Trois voyants nez / gauche / droite (bloc TRAIN dans la colonne de droite, à côté des messages, et onglet MOTEURS) :
  vert = sorti et verrouillé, rouge = en transit, éteint = rentré, rouge clignotant = train rentré trop bas.

## Descente depuis l'hypersonique (v1.2.6)
- Plonger fait exploser la pression dynamique q (limite structurale 100 kPa) : l'avion garde sa vitesse
  alors que l'air devient dense. Instruction **`DESCENTE [kPa]`** : descente à q constant (50 kPa par défaut),
  manette réduite ; l'avion décélère en descendant puis se met en palier automatiquement en subsonique sous le FL350.
- Protections (désactivées par FBW OVERRIDE) : le pilote auto limite sa pente quand q approche la limite ;
  la loi de vol limite l'angle de piqué selon le Mach (~-4° à M6, -10° à M2) et cabre automatiquement si la q
  prévue à 8 s dépasse 80 kPa. Aérofreins plus efficaces en supersonique.

## Capteurs thermiques (v1.2.7)
- `CAPTEUR 101 OFF` inhibe un capteur par son numéro (affiché dans la liste, ex. 101 = nez) : il n'alarme plus
  et apparaît « INHIB ». `CAPTEUR 101 ON` le réactive, `CAPTEURS ON` réactive tout.
- Page THERMIQUE : clic sur un point du schéma = sa ligne est surlignée dans la liste et une étiquette
  (numéro, nom, valeur) s'affiche ; clic sur une ligne = le point clignote sur le schéma. Re-clic = désélection.

## Auto-manette : vitesse gérée / sélectionnée (v1.2.9)
- **Sélectionnée** : `MACH 2.7` ou `KEAS 300` fixent une consigne (FMA « A/THR 300KEAS »).
- **Gérée** (FMA « A/THR 210 AUTO ») : `VITESSE AUTO`, automatique à l'armement ILS (touche L) et après `DECOLLAGE`.
  Approche ILS : 250 KEAS au-delà de 12 NM, ~210 entre 12 et 7 NM, puis vitesse d'approche selon la masse ;
  aérofreins automatiques si trop rapide, RETARD (manette réduite, A/THR off) à l'arrondi.
  Hors approche : 250 KEAS sous 10 000 ft sol, 350 KEAS au-dessus (plafond Mach 0.9).

## Enregistreur de vol (v1.2.11)
- Chaque vol est enregistré (trace 2 Hz + journal) dans `~/Library/Application Support/Darkstar/vols/`,
  sauvegardé toutes les 30 s. Au crash : analyse automatique (cause, état au crash, 60 dernières secondes,
  diagnostic et recommandations) affichée sur le PFD et écrite dans `<date>_CRASH.txt`.
- Instructions : `FDR` (enregistrer maintenant), `ANALYSE` (analyse du vol ou du dernier crash).

## ILS manuel (v1.2.12)
- Touche L : l'ILS est **armé** (FMA « LOC* » / « G/S* »), le pilote auto garde son cap et son altitude.
  LOC capturé dans l'axe, devant la piste, à moins de 25 NM ; G/S capturé en arrivant par en dessous du plan.
  Sens d'approche figé dès l'armement. Au-delà de la mi-piste sans toucher : remise des gaz automatique.
- Trop haut ou trop rapide à l'armement : avertissement ; descendre d'abord (DESCENTE / ALT) ou utiliser ATTERRIR.

## Fin de vol, page FCS, infos éphémères (v1.2.13)
- `FIN` : termine le vol (simulation figée), sauvegarde l'enregistrement et affiche un débriefing
  (durée, distance, Mach/altitude max, q, peau, g, carburant consommé, points d'essai, atterrissage, issue).
  ENTRÉE : nouveau vol. `QUITTER` : sauvegarde et ferme l'application.
- Onglet **0 FCS** : loi de vol (normale / directe sous FBW OVERRIDE), protections (incidence, g, haute
  vitesse, piqué maxi, entrée d'air scram, inclinaison, données air) avec état ACTIVE / LIMITATION / INHIBÉE,
  jauges valeur/limites, manche (ordre pilote vs loi FCS), élevons et dérives.
- Infos éphémères sur l'horizon (~3,5 s) : instructions collationnées, captures LOC/G/S, points d'essai,
  allumages, décollage/toucher, remises des gaz, passages de Mach, annonces radio-altimètre (2500…10 ft).

## Simulateur d'essai avancé (v1.3.0)
- **Écran Darkstar aux proportions du cockpit** : 6 boutons carrés au-dessus (ils sélectionnent les pages
  MOTEURS, ALARMES, FCS, LIMITES, ÉLEC/ENV, THERMIQUE ; bouton allumé = page affichée), voyant, PFD en haut
  et trois volets FUEL / caméra (« Camera unavailable » + coordonnées) / HSI.
- **10 pages** sur deux rangées d'onglets (touches 4-9 et 0 pour les 7 premières).
- **ALARMES** : panneau de 32 annonciateurs (ambre = caution, rouge clignotant = warning) et injection de
  pannes : `PANNE ENGL|ENGR|GENL|GENR|POMPE|ADC|FCS|HYD|REFROID|PORTES|TRAIN|FUITEH2 [OFF]`, `PANNES OFF`.
  Train bloqué → `TRAIN SECOURS`.
- **MOTEURS** : nacelles TBCC « over-under » (FWD/AFT, GEN ON/OFF/FAIL, RPM %, EGT/CIT en °F, DOORS °) ;
  en stato/scram le conduit inférieur s'anime et prend le relais.
- **LIMITES** : seuil d'explosion de la chambre de combustion (manette vs Mach, stato et scram) et seuil de
  destruction des gouvernes (braquage vs KEAS) avec le point de vol courant. En loi normale un limiteur
  protège les gouvernes ; sous FBW OVERRIDE ou panne FCS, un braquage excessif à forte q les détruit.
- **ÉLEC/ENV** : batterie, pile à combustible H2/O2 (STS %), génératrices, bus essentiel ; sélecteurs
  TEMP COLD/WARM, FACEHEAT OFF/1-7, TEMP IND CKPT/E BAY, HOLD AUTO TEMP/MAN. Batterie vide = liaison perdue.

## Cartes réelles et terrain 3D (v1.4.0)
- **Carte** : tuiles réelles en projection Mercator, bouton **PLAN / SAT** (plan gris foncé Esri avec noms
  de lieux OpenStreetMap, ou imagerie satellite Esri World Imagery). Zoom jusqu'au niveau des rues.
- **Horizon artificiel (SVS)** : comme dans MSFS, imagerie satellite drapée sur le **relief réel**
  (AWS Terrain Tiles), détail progressif autour de l'avion, voile de brume vers l'horizon.
- Le **modèle de vol utilise le relief réel** (sol aplani autour des pistes) : attention au terrain en montagne.
- Tuiles téléchargées en arrière-plan et gardées en cache dans `~/Library/Caches/Darkstar/tiles` ;
  hors ligne, retour automatique à la carte Natural Earth et à un sol plat.
- **Roulis libre sur 360°** (tonneaux), en manuel comme sous autopilote.

## Écran moteurs fidèle, horizon nouvelle génération (v1.5.0)
- **Moteurs** reproduits d'après l'écran du cockpit : silhouette grise, turbine claire (cône, GEN ON,
  RPM %), EGT et CIT en °F, DOORS, repères orange d'entrée et de tuyère, contours arrondis. En stato /
  scram, le **conduit inférieur** s'illumine : dégradé jusqu'à la chambre de combustion, filets
  d'écoulement animés, jet avec losanges de choc (scram), pastille mode + poussée.
- **Horizon** : rose des caps posée sur la ligne d'horizon, **tunnel dans le ciel** (portes 3D le long
  de la route de l'autopilote, vertes sur le plan de descente ILS), **alerte relief** colorant le terrain
  proche de l'altitude de l'avion (ambre < 500 ft sous l'avion, rouge au-dessus).
- Pistes : marquages (seuils, axe, zone de toucher) de nouveau visibles sur le relief réel.
- Vision synthétique en mode réaliste uniquement (touche H retirée). Schémas aux tracés arrondis.

## Reconnaissance (v1.6.0)
Le SR-72 est un avion de reconnaissance : sa charge utile est simulée.
- **Caméra EO/IR à la verticale** : le volet caméra de l'écran Darkstar filme le sol réel (imagerie
  satellite), cap en haut, réticule, échelle, grossissement x1 à x32 (flèches du volet ou `ZOOM 8`),
  mode visible `EO` ou infrarouge `IR`. Qualité d'image **NIIRS** calculée : résolution au sol (GSD,
  fonction de la hauteur et du zoom), visée oblique (> 10° d'inclinaison), hublot chaud à haut Mach.
- **Radar SAR** à visée latérale, tout temps : fauchées de 15 à 70 km à gauche et à droite (visibles
  sur la carte), au-dessus de 30 000 ft.
- **8 objectifs** (lettres A à H) avec un NIIRS requis ; une image insuffisante peut être améliorée en
  repassant. Stockage embarqué (512 Go) et transmission au sol : rapide en LOS, lente en SATCOM.
- Page **RECON** (11e onglet) : capteurs, qualité prévue, mémoire, transmission, objectifs et guidage.
- Instructions : `CAMERA ON|OFF|EO|IR`, `ZOOM 1..32`, `SAR ON|OFF`, `CIBLE B`, `DIRECT CIBLE`
  (l'autopilote rejoint la cible sélectionnée), `RECON`.

## Correctifs v1.6.1
- **Fuite mémoire corrigée** (jusqu'à 56 Go, fermeture du jeu par macOS) : quand la cadence d'affichage
  chutait, des tuiles décodées mais pas encore envoyées au GPU étaient redemandées et décodées en double
  sans fin. Elles restent maintenant « en cours » jusqu'à leur envoi, avec contre-pression des fils de
  décodage. Cache GPU agrandi : plus de rechargements incessants (CPU ~70 % -> ~20 %).
- **Trafic aérien supprimé** (avions IA, TCAS, alertes et sons associés).
- Aide au décollage manuel : « ROTATION : FLECHE BAS (TIRER) » s'affiche à la vitesse de rotation.
- Diagnostic : `DARKSTAR_PERF=1` affiche la cadence et l'état du cache de tuiles dans le terminal.

## Horizon de nouvelle génération (v1.7.0)
- **FMA** (annonciateur de modes) : poussée / latéral / vertical / AP, actif en vert, armé en cyan.
- **Trajectoire prédite 3D** (30 s, 60 s au-delà de Mach 3) avec repères 10/20/30 s, calculée sur le
  facteur de charge et l'inclinaison réels ; couleur selon la **marge au-dessus du relief réel** (vert,
  ambre < 150 m, rouge = impact) ; croix au point d'impact et alerte **TERRAIN T-xx s** à chevrons.
- **Repères 3D** de la destination (magenta) et de l'objectif de reconnaissance (jaune) avec distance et
  ETA ; au-delà de l'horizon, posés sur la ligne d'horizon ; hors champ, flèche au bord avec l'écart de cap.
- **Couloir hypersonique** : chaîne TURB > RAM > SCRAM (prochaine transition et Mach restant), barres q
  (couloir 25-90 kPa, limite 100) et température de peau.
- **Énergie** : autonomie JP-7 et H2, rayon d'action, JP-7 estimé à l'arrivée.
- **Indexeur d'incidence** à côté du vecteur vitesse (limite de la loi en ambre).
- Échelles : bande basse vitesse, repère VAPP, tendance d'altitude 6 s, minimums ; inclinaison chiffrée > 30°.

## Système de reconnaissance complet (v1.8.0)
- **Caméra EO/IR sur tourelle** : `CAMERA NADIR` (verticale) ou `CAMERA TRACK` (poursuite de l'objectif
  jusqu'à 60° hors verticale : distance oblique et obliquité dégradent la qualité NIIRS).
- **Radar SAR** : `SAR STRIP` (bandes latérales 15-70 km, NIIRS 3,5) ou `SAR SPOT` (objectif sélectionné
  jusqu'à 150 km sur le côté, NIIRS 5).
- **ELINT** : détection des émetteurs radar dans l'horizon radar, relèvements toutes les 2 s,
  triangulation par moindres carrés avec cercle d'erreur ; varier le relèvement accélère la localisation.
- **Menaces sol-air** (émetteurs d'exercice fictifs) : domaine portée / plafond / Mach maximal. Dans le
  domaine : alerte MENACE, tir après 12 s, impact 25 s plus tard (abattu) sauf sortie du domaine
  (monter ou accélérer : le SR-72 se protège par la vitesse et l'altitude). `MENACES OFF` pour les désactiver.
- **11 objectifs** IMINT / SAR / ELINT avec priorités P1-P3 et score.
- **Photothèque** : vignettes rendues depuis l'imagerie réelle (EO couleur, IR vert, SAR gris chatoyé),
  agrandissement et métadonnées, transmission au sol par priorité (LOS rapide, SATCOM lente).
- **Planification** : `PLAN RECON` (route au plus proche voisin), `ROUTE RECON` (l'autopilote enchaîne
  les objectifs), `DIRECT CIBLE`, `PHOTO` ; route, émetteurs, domaines et relèvements sur la carte.
- Page RECON en 4 sous-pages : CAPTEURS, OBJECTIFS, ELINT / MENACES, PHOTOTHEQUE.
- Horizon agrandi (PFD sur 66 % de l'écran Darkstar) ; tuiles « Map data not yet available » ignorées.

## Météo, vent, menaces et HUD éphémère (v1.9.0)
- **Météo procédurale** (`METEO CALME|BEAU|NUAGEUX|COUVERT|ORAGEUX`) : cumulus, couches de stratus,
  cumulonimbus à enclume (sommets FL380-FL520) ; radar météo sur la carte (vert / gris / jaune-rouge).
- **Nuages 3D sur l'horizon** : nuages volumétriques éclairés par le dessus, masqués par le relief,
  éclairs dans les orages ; voile léger en IMC (la vision synthétique garde le relief visible).
- **Vent** fonction de l'altitude (couche limite, courant-jet vers FL350 jusqu'à ~150 kt, stratosphère
  calme) : dérive de l'avion, vitesse sol, vecteur vitesse sur la route sol, losange de route sur
  l'échelle de cap ; l'autopilote tient la route sol en NAV/LOC (autoland validé par vent de travers).
- **Turbulence** dans les nuages (sévère dans les orages), mécanique près du sol, en air clair près du jet.
- **Menaces sur l'horizon** : RWR (relèvement, distance, accrochage), symboles 3D des émetteurs
  (VEILLE / POURSUITE / LOCK / LAUNCH), missile visible en vol, bandeau MISSILE LAUNCH avec temps
  d'impact et consigne d'esquive.
- **Infos éphémères façon HUD** : vent, RWR, couloir hypersonique et énergie apparaissent quand elles
  changent ou deviennent critiques puis s'effacent ; survol de l'horizon à la souris ou `HUD` (10 s)
  pour tout afficher.
- v1.9.1 : portée d'accrochage de la caméra portée à 80° hors verticale (≈ 155 km devant à 90 000 ft),
  indicateur « LOCK CIBLE » et compte à rebours « LOCK DANS ... » dans le volet caméra.

## Ravitaillement en vol autonome (v1.10.0)
- `TANKER` : ravitailleur SHELL 71 (type KC-46) en hippodrome à FL250 / 300 KEAS, 20 NM devant sur la
  route (ou `TANKER KEDW` au-dessus d'un aérodrome, `TANKER OFF` pour le renvoyer), 40 t disponibles.
- `RAVITAILLEMENT` (ou `REFUEL`, `AAR`) : séquence autonome comme sur un drone — rendez-vous (poursuite,
  rattrapage avec profil de décélération, aérofreins), jonction sur la trace du ravitailleur, capture
  en précontact (60 m derrière, 12 m sous), contact sous la perche (32 m / 9 m), transfert de JP-7 à
  2,5 t/min jusqu'au plein, déconnexion et dégagement. Refusé au-dessus de Mach 1,5.
- `DECROCHER` ou touche X : déconnexion immédiate.
- Horizon : ravitailleur 3D avec perche (déployée jusqu'au réceptacle au contact), repère distance/ETA,
  directeur de ravitaillement (phase, écarts avant/arrière, gauche/droite, haut/bas, feux UP/ALT/DOWN
  et AFT/POS/FWD, jauge et quantité transférée). Carte : ravitailleur et hippodrome.

## Alertes carburant bingo (v1.11.0)
- **Bingo automatique** = carburant pour rejoindre la destination (régime actuel en subsonique, sinon
  croisière de planification) + approche (1,5 t) + réserve finale (3 t). `BINGO 8` pour l'imposer
  (tonnes), `BINGO AUTO` pour revenir au calcul, `BINGO` seul pour l'afficher.
- Niveaux : **JOKER** (bingo + 4 t, information), **BINGO FUEL** (caution), **MIN FUEL** (réserve
  atteinte, warning), **EMERGENCY FUEL** (< 1,5 t) ; **H2 BINGO** quand l'hydrogène tient moins de
  3 min en stato/scram.
- Horizon : bandeau HUD au changement de niveau (12 s, ou survol) avec JP-7 / bingo, cap, distance,
  temps et carburant nécessaires pour le retour, ravitailleur disponible ; ensuite annonciateur compact
  permanent à partir du bingo ; chevron ambre du cap de retour sur l'échelle de cap.
- Alarmes maîtres, messages et sons (caution / warning) associés.

## Missiles et contre-mesures (v1.12.0)
- **Missiles sol-air simulés** (sites d'exercice fictifs) : après accrochage (12 s, 26 s sous ECM) le
  site tire un vrai missile — propulsion puis vol freiné, poursuite anticipée, facteur de charge qui
  s'effondre en altitude, rayon létal 40 m. Il peut manquer, être leurré ou tomber à court d'énergie :
  monter et accélérer restent la meilleure défense du SR-72. Missile visible en vol sur l'horizon et la carte.
- **Contre-mesures (CMDS)** : `CHAFF` (paillettes, contre les missiles radar, bien plus efficaces quand
  le missile est par le travers), `FLARE` (leurres IR, contre le SAM mobile infrarouge), `ECM ON|OFF`
  (brouilleur : accrochage plus long, guidage radar dégradé), `CMDS AUTO|MAN` (programme automatique
  sous 18 km). Compteurs sur l'horizon sous le RWR.
- **HACM** (4 missiles hypersoniques Mach 7, portée 324 NM) : `TIR I|J|K` ou bouton TIR HACM sur un site
  localisé par l'ELINT ; tir au-dessus de 30 000 ft et de Mach 2. Impact sur la position estimée : le
  site n'est détruit que si l'erreur ELINT est inférieure à 400 m ; un site détruit n'émet plus.
- Page **ARMEMENT** (12e onglet, instruction `ARMEMENT`) : contre-mesures, missiles en vol (distance,
  vitesse, temps d'impact, leurrés), HACM et sites tirables.

## Procédure d'urgence (v1.13.0)
- `EMERGENCY` (ou `URGENCE`, `MAYDAY`) : MAYDAY / transpondeur 7700, puis décision automatique dans
  cet ordre :
  1. **ravitaillement en vol** si un ravitailleur est joignable avec le carburant restant (ou le
     ravitailleur d'alerte si l'autonomie dépasse 20 min et qu'il reste plus de 5 t), sous Mach 1,5 ;
  2. sinon **terrain joignable le plus proche** : au carburant (moteurs disponibles) avec descente
     hypersonique, réouverture des entrées et redémarrage des turbines si besoin puis atterrissage
     automatique ; ou en **vol plané** (finesse 7) si les moteurs sont perdus ;
  3. sinon **éjection** : siège, parachute, balise de détresse avec la position, effacement des
     données et des clés, puis **autodestruction** de la cellule.
- Réévaluation automatique en cas d'échec (ravitaillement abandonné, turbines qui ne redémarrent pas,
  autoland refusé, terrain hors de portée en plané).
- `EMERGENCY OFF` pour annuler ; `EJECTION CONFIRME` pour s'éjecter immédiatement.
- Bandeau EMERGENCY 7700 sur l'horizon avec l'option en cours ; compte à rebours d'autodestruction.

## AP MAX (v1.13.1)
- `AP MAX` : l'autopilote exploite tout le domaine de la **loi FBW normale** au lieu de ses limites de
  confort — facteur de charge jusqu'à 95 % de la limite de la loi (2,85 g, 1,9 g au-delà de Mach 4),
  inclinaison jusqu'à celle du virage en palier correspondant (≈ 67° / 58°), vitesses de tangage et de
  roulis complètes, vario jusqu'à 35 % de la vitesse, incidence scram 9°. Les protections (incidence,
  facteur de charge, q, entrée d'air) restent actives : seul FBW OVERRIDE permet d'aller au-delà.
  Exemple : virage de 90° à Mach 3 / FL700 en 77 s au lieu de 207 s.
- `AP NORMAL` : retour aux limites de confort. FMA : « AP1 MAX » en ambre. Approche ILS et autoland
  restent toujours en mode confort.

## Vue cockpit (v1.14.0)
- Touche **K** ou instruction `COCKPIT` : vue depuis le siège, d'après l'intérieur du Darkstar — vue
  extérieure réelle (imagerie, relief, nuages, ravitailleur, pistes) par les grandes fenêtres
  latérales, arceaux de verrière, **pyramide centrale** portant l'écran Darkstar (interactif, avec ses
  6 boutons), cadran, DSPLY et boîtier radio (transpondeur 1200 / 7700 en urgence) au sommet, écran
  moteurs à gauche, jauges CG et H2 à droite, interrupteurs gardés rouges **SCRAM ENABLE**,
  **EMER FUEL DUMP**, **EMER H2 DUMP** (fonctionnels), levier de train et trois vertes, manche,
  manette des gaz sur la console gauche (suit la manette réelle).
- **Clic droit glissé** : tourner la tête (l'intérieur suit) ; double clic droit : recentrer.
- **H** : se pencher vers l'écran Darkstar (affiché en grand) ; `COCKPIT HUD` : HUD vert facultatif
  (le Darkstar n'en a pas). K de nouveau : retour à la station sol.

## Cockpit 3D texturé (v1.15.0)
- La vue cockpit (K) est désormais un **vrai cockpit 3D** dans le repère de l'avion, rendu avec la même
  caméra que la vue extérieure (parallaxe réelle en tournant la tête au clic droit) : arceaux de
  verrière, plafond, **pyramide centrale**, appuis de fenêtres nervurés, consoles latérales à boutons
  éclairés, plancher antidérapant, manche avec soufflet, manette des gaz qui suit la poussée.
- **Textures procédurales** générées au démarrage (métal brossé, platine vissée et biseautée, parois
  nervurées, antidérapant, consoles, soufflet jaune/noir) et éclairage par face depuis la verrière.
- Les instruments (écran Darkstar, écran moteurs, radio, DSPLY, jauges CG/H2, interrupteurs gardés,
  levier et voyants de train) sont posés sur leurs emplacements 3D projetés et restent interactifs ;
  ils se masquent quand on regarde sur le côté. H : écran Darkstar en grand.
- v1.16.0 : cockpit remodelé d'après l'intérieur du Darkstar — arceaux tubulaires rivetés (courbes),
  ciel de cabine épousant les fenêtres, pyramide étroite à arêtes chanfreinées et ailes latérales,
  lunettes d'instruments en relief, boutons éclairés et capots rouges en 3D, appuis rembourrés,
  consoles inclinées denses, manette bi-levier, manche cylindrique à soufflet annelé ; palette
  quasi noire, éclairage lissé par sommet depuis les fenêtres, atlas de textures unique, rendu par lots.
- v1.17.0 : cockpit enrichi — pièces arrondies (arêtes chanfreinées), reflets des fenêtres sur les
  métaux, capots rouges SCRAM ENABLE / EMER FUEL / EMER H2 DUMP en 3D sur les ailes de la console
  (comme sur l'appareil), boutons verts sous l'écran moteurs, poignée d'éjection jaune et noire,
  bourrelets du siège, rangées d'interrupteurs à bascule en relief sur les consoles latérales.
- v1.18.0 : cockpit **modélisé dans Blender** (`tools/cockpit_model.py`, régénérable) — courbes en
  tubes, chanfreins réels, occlusion ambiante cuite par Cycles, ~27 000 faces ; chargé depuis
  `assets/cockpit.obj` et rendu avec un vrai tampon de profondeur (occlusion exacte), leviers de
  manette animés.
- v1.19.0 : vue cockpit retirée (touche K, commande COCKPIT, modèle 3D) ; retour à la station sol seule.
- v1.20.0 : **horizon v2** (évolution type Hornet → Super Hornet) — vision synthétique sur toute la
  largeur de l'écran, échelles vitesse / altitude / variomètre translucides posées sur l'image,
  bandeau de modes unique (MENU, FMA, mode TBCC, liaison), arc d'inclinaison en haut avec pointeur
  de ciel, ruban de cap avec relèvement destination, blocs de données lisibles sur ciel clair.
- v1.21.0 : **ressenti de vol** (commande `RESSENTI ON/OFF`, actif par défaut) — vibrations de la vue
  (turbulence, buffeting près du décrochage, en transsonique, à forte pression dynamique ou fort
  facteur de charge, vibration du scramjet), inertie de la tête (la vue s'enfonce sous g et retarde
  sur le roulis), à-coups (toucher des roues, mur du son, allumage scram / PC), roulage sur la piste,
  voile gris / rouge sous facteur de charge, lueur de plasma en hypersonique dense, grondement de
  structure et bang supersonique.
- v1.22.0 : **météo réelle et horizon intelligent** — prévision Open-Meteo de l'heure courante (gratuit,
  sans clé) sur une grille 5 x 5 autour de l'avion, 12 niveaux de 1000 à 30 hPa (vent, température,
  humidité, nébulosité) + CAPE, précipitations, nébulosité basse / moyenne / haute. Vent, turbulence en
  air clair (cisaillement réel), nuages et orages générés d'après ces données ; repli simulé hors
  ligne (`METEO REEL` par défaut, `METEO ORAGEUX`... pour simuler). Visualisation 3D dans l'horizon
  (`METEO 3D ON/OFF`) : flux de particules de vent coloré selon le danger (épaisseur selon
  l'humidité), vecteurs de vent devant l'avion, volumes filaires autour des cumulonimbus, nappes de
  turbulence en air clair ; bloc météo avec source, température extérieure, légende ; alerte du danger
  le plus fort sur la trajectoire.
- v1.23.0 : **radar météo façon Airbus** (`WXR`) — antenne balayant ± 60° (image rafraîchie au passage
  du faisceau), échos vert / jaune / rouge d'après les cumulonimbus, cumulus développés et
  précipitations réelles, turbulence en magenta dans les 40 NM (WX+TURB), inclinaison AUTO
  (balayage multiple) ou manuelle (`WXR TILT -3`, faisceau de 3,5°), portée de l'écran de navigation
  (max 320 NM, `WXR RANGE 160`). Dans l'horizon (`WXR HORIZON ON/OFF`) : rideaux translucides aux
  échos significatifs et bande de synthèse colorée sur la ligne d'horizon.
- v1.23.1 : zones orageuses de forme irrégulière (étirement, bords déchiquetés, lobes) dans l'horizon,
  sur le radar météo et sur la carte ; flèches de vent retirées de l'horizon.
- v1.23.2 : particules de flux de vent retirées de l'horizon (restent : zones orageuses, nappes de
  turbulence, radar météo, bloc vent).
- v1.24.0 : **perte du véhicule réaliste** — cascade de pannes selon la cause (rupture en vol,
  feu / explosion, missile, perte électrique, impact, terminaison FTS) avec messages type ECAM,
  panneau d'alarmes qui s'allume en « sapin de Noël », alarme continue, bandeau « FLT CTL —
  commandes de vol sans réponse », télémétrie corrompue (déchirures, trames perdues) et drapeaux
  rouges ATT / FPV / SPD / ALT / V/S / HDG ; puis perte du signal : neige, écrans barrés d'une croix
  rouge, dernière trame valide (position, niveau, vitesse, cap, vario, facteur de charge) et cause
  probable ; analyse de l'enregistreur de vol ensuite.
- v1.25.0 : **page SYSTEMES** (onglet SYSTEMES), d'après l'écran principal du Darkstar : servitudes
  (hydraulique, électricité, pile H2, oxygène, baie avionique), vue en plan structure / thermique au
  contour orange (organes colorés selon leur état, capteurs de température), tableau des moteurs
  (turbines G / D, statoréacteur, scramjet), éventail du radar météo, échelles de centrage et
  d'incidence, vue en plan carburant (réservoirs JP-7 et H2 remplis selon le niveau), rangée
  d'icônes d'accès direct aux pages.
- v1.25.1 : horizon — annonces d'événements aérofreins (sortis / rentrés, auto) et freins (frein de
  parc serré / desserré, freinage, freins armés / relâchés) ; mémos permanents AEROFREINS (ambre si
  poussée), FREIN PARC (ambre si poussée au frein), FREINAGE avec décélération.
- v1.26.0 : informations caméra sur l'horizon (mode EO/IR, nadir/poursuite, zoom, GSD, NIIRS, raison
  d'image dégradée, dépointage, LOCK CIBLE ou compte à rebours) ; position de l'avion sur l'horizon ;
  l'image caméra reste dégagée. Volet carburant refait : silhouette du Darkstar de la page SYSTEMES
  avec réservoirs JP-7 / H2 remplis selon le niveau, débit et quantités à gauche, pression et
  pompes à droite.
- v1.26.1 : bloc radar météo sur l'horizon (mode WXR / WXR+TURB, inclinaison, portée, écho le plus
  significatif avec position horaire et distance, couleur selon l'intensité) ; annonce retirée de
  l'écran de navigation.
- v1.27.0 : **flotte et liaison de données** — au lancement, choix du Darkstar (FTV-01 à FTV-04,
  disponibilité réelle : maintenance, en vol avec une autre station), du départ (point d'attente :
  instruction `ALIGNEMENT` pour rouler jusqu'à la piste ; ou aligné sur la piste) et établissement
  de la liaison (poignée de main en 5 étapes). Chemins : LOS (Edwards / Palmdale), stations sol
  relais, avions relais BACN, SATCOM, secours Iridium (urgence seulement) ; horizon radio selon
  l'altitude, occultation plasma en hypersonique dense, pannes `PANNE LIAISON` / `PANNE SATCOM`.
  Bascule automatique ; à la perte : télémétrie figée, ordres non transmis, l'avion maintient cap
  et altitude puis déclenche lui-même l'urgence après 5 min ; reconnexion via le relais choisi
  (panneau sur l'horizon ou `RECONNEXION`, `RELAIS SOL KNID`, `RELAIS BACN 1`, `RELAIS SECOURS`).
  `EMERGENCY OVERRIDE` : vol plané moteurs au ralenti puis autoland ; `EJECTION CONFIRME` : boîte
  noire éjectée avec la capsule, données sauvegardées.
- v1.28.0 : **bannière d'approche** discrète en bas de l'horizon (ILS dans les 15 NM ou autoland) :
  phases (IAF, LOC, G/S, FLARE, ROLLOUT, ARRÊT ; en manuel LOC, G/S, MINIMUMS, TOUCHER, ROULAGE),
  profil vertical avec le fil du plan de descente à 3°, arrondi, piste, repères, traînée et avion
  abstrait, écart au plan. Silhouette du Darkstar de la page SYSTEMES partout (thermique, FCS,
  symbole avion de l'écran de navigation et de la carte, écran de connexion).
- v1.28.1 : **autoland plané réellement sans moteur** (`ATTERRIR PLANE`, et via `EMERGENCY OVERRIDE`
  qui coupe turbines / statoréacteur / scramjet et vidange JP-7 et H2) : profil façon navette —
  pente extérieure de 9° vers un point d'aboutissement 4,5 km avant le seuil, vitesse tenue aux
  aérofreins, pré-arrondi anticipé vers une pente intérieure de 3°, train à 2 NM, arrondi au-dessus
  du seuil ; poussée et manette nulles imposées, pas de remise des gaz. Essai de vol automatique :
  14 NM d'Edwards moteurs coupés → toucher à 109 KEAS, -618 ft/min, arrêt sur la piste, poussée
  maximale mesurée 0 N.
- v1.28.2 : liaison permanente en exploitation normale (couverture SATCOM mondiale, pas
  d'occultation plasma, connexion initiale toujours établie) ; la perte de liaison ne survient que
  sur incident (panne émetteur, panne SATCOM hors portée radio, perte du bus électrique), et le
  canal de secours Iridium reste disponible pour l'EMERGENCY OVERRIDE.
- v1.29.0 : **deuxième chance** après la perte du véhicule sur incident : bouton sous l'écran LOS
  (une tentative par le secours Iridium, poignée de main de 8 s) ; selon la cause, le véhicule peut
  répondre (perte électrique 70 %, explosion moteur 50 %, gouvernes 35 %, missile 25 %, rupture
  20 / 10 %, impact ou autodestruction jamais) : l'autonomie de bord a stabilisé l'avion, moteurs
  perdus, liaison d'urgence seulement → EMERGENCY OVERRIDE ou EJECTION CONFIRME. Injection
  d'essai : `INCIDENT ELEC | MOTEUR | GOUVERNES | STRUCTURE`. **Surveillance des chambres** à la
  place du « % santé » : cinq courbes sur 3 min (EGT, parois stato / scram, excès de carburant,
  usure cumulée) avec seuils et limites ; état calculé (NOMINAL, SURVEILLANCE, DÉGRADÉ, CRITIQUE,
  DÉTRUITES) d'après marges, temps au-delà des seuils et tendance de l'usure, avec la cause.
- v1.29.1 : horizon agrandi (écran principal 67 % de la largeur, horizon 71 % de sa hauteur) et
  données réagencées : alerte carburant sous l'arc d'inclinaison sur fond sombre, radar météo sur
  une ligne compacte, repères hors champ sous la ligne d'horizon, rappel de saisie limité au début
  de l'essai, statut autoland porté par la bannière d'approche ; pompes carburant ajustées.
- v1.29.2 : **bords de carte** — tuiles correctement placées quand la vue chevauche ±180°,
  calottes polaires (au-delà de 85°, hors projection Mercator) affichées en banquise avec repère,
  centre de carte limité à ±80° en suivi. **Chambres** : usure 4 fois plus lente avec alertes à
  50 %, 30 % et 15 % (sans pourcentage affiché), inertie thermique des parois de 20 s, alerte dès
  le seuil de paroi chaude, compte à rebours de 20 s au-delà de la limite avant la rupture ; la
  rupture détruit les deux moteurs d'un coup sans perdre la cellule (vol plané, EMERGENCY OVERRIDE
  ou éjection). Pire cas mesuré (manette 200 %, override, Mach 9,8) : 55 s entre la première
  alerte et la rupture.
- v1.29.3 : deuxième chance garantie — le véhicule répond toujours à la reconnexion par le secours
  Iridium, sauf s'il a percuté le sol (ou s'est autodétruit après éjection).
- v1.29.4 : après la reconnexion de secours, **toutes les instructions** passent par Iridium
  (latence 2,5 s, manche indisponible) ; l'avion refuse ce qu'il ne peut pas exécuter.
  **Panneau d'alarmes cohérent** : le « sapin de Noël » n'allume que les systèmes touchés par
  l'incident puis ceux qui en dépendent (moteurs → génératrices / FADEC / hydraulique,
  hydraulique → FCS / train / portes d'entrée d'air, électricité → calculateurs...) ; à la
  récupération, chaque voyant de panne allumé devient une panne réelle (FCS en loi directe,
  hydraulique, génératrices, train bloqué → sortie par gravité en autoland plané...).
- v1.29.5 : EMERGENCY OVERRIDE corrigé (rejeu du vol utilisateur) — train sorti seulement en courte
  finale, vitesse tenue pendant le plané, cône d'alignement façon navette quand l'avion est trop
  haut (spirale tangente à l'axe, pente planifiée), gestion d'énergie totale aux aérofreins en
  finale. Essais : départ FL459 à 16 NM, FL300 au nord, FL150 par le travers → posés sur la piste.
- v1.30.0 : **minimums** en approche ILS / autoland — « APPROACHING MINIMUMS » (300 ft), puis
  « MINIMUMS » (200 ft) avec choix CONTINUE / GO AROUND sur l'horizon (boutons ou instructions
  `CONTINUE`, `GO AROUND`) ; sans décision à 60 ft l'approche continue ; remise des gaz : pleine
  poussée, montée 3000 ft sol, train rentré, autoland relancé (impossible en plané sans moteur).
  **Reconnexion immédiate** (remplace la « 2e chance ») : l'avion reprend exactement l'état de la
  dernière trame avant la déconnexion (attitude, vitesse, configuration, modes, pannes réelles),
  liaison rétablie sur le chemin précédent ; le panneau d'alarmes reprend l'état réel.
- v1.30.1 : **reconnexion = l'avion endommagé reprend**, pas réparé — l'avion reprend l'état de vol
  précédant la perte avec les dégâts de l'incident (chaque système touché du panneau devient une
  panne réelle) ; liaison en **mode dégradé** (télémesure + terminal, manche indisponible, bandeau
  sur l'horizon) avec instructions refusées selon les dégâts (gouvernes / hydraulique → pas de
  pilotage AP ; moteurs détruits → pas de commande moteur ; électricité → capteurs hors tension) ;
  EMERGENCY OVERRIDE et éjection toujours possibles ; TOUT RÉPARER lève le mode dégradé.
  **DA** réglable (`DA 250`, seuil + hauteur), affichée sur l'altimètre (cyan, ambre en dessous),
  repère MIN calé dessus ; annonces 1000, 500, 100 ABOVE, APPROACHING MINIMUMS, MINIMUMS,
  50-40-30-20-10, RETARD.
- v1.30.2 : EMERGENCY OVERRIDE — arrivée par le sud-ouest corrigée : cône d'alignement à rayon
  adapté (virages à 45° en plané), sortie au point de tangence seulement près du profil, vitesse
  tenue en approche du cercle, raccourci vers l'axe choisi selon la pente, finale pouvant plonger
  jusqu'à ~19° aérofreins sortis, arrondi anticipé à fort taux de chute. Essais : FL459 à 16 NM,
  FL300 au nord, FL250 au sud-ouest → posés sur la piste sans poussée.
- v1.30.3 : EMERGENCY OVERRIDE — cas « FL150 très proche du terrain » corrigé : pente de la
  spirale asservie à la pente réellement suivie (virages à 45°), sortie dès que l'avion est aligné
  dans l'axe, S-turns en finale pour dissiper un excès d'énergie, correction plus forte en courte
  finale. Quatre départs d'essai (FL459 à 16 NM, FL300 nord, FL250 sud-ouest, FL150 à 7,5 NM par
  le travers) → posés et arrêtés sur la piste, poussée nulle.
- v1.30.4 : EMERGENCY OVERRIDE — prise en compte du vent (dernier vol : posé 500 m court avec ~20 kt
  de face en finale). Profil plané calculé en distance « air » (vent de face → plus de hauteur
  requise), sortie de spirale avec marge de vent, VAPP majorée de la moitié du vent de face,
  correction forte sous le profil en échangeant l'excès de vitesse contre de la hauteur. Essais :
  7 départs, dont le vol rejoué avec 20 kt de face et deux cas vent arrière / travers.
- v1.30.5 : reconnexion immédiate — plus aucune panne injectée. L'avion reprend exactement l'état et
  les pannes réelles du moment de la déconnexion ; le « sapin de Noël » de l'écran de perte du signal
  reste une indication et n'est plus converti en pannes. Mode dégradé (manche indisponible, terminal)
  et refus d'instructions basés sur les pannes réellement présentes.
- v1.30.6 : DA / minimums seulement pendant une approche réelle (autoland engagé ou ILS armé /
  capturé, en vol) — plus d'affichage « DA » ni de ligne MIN au sol ou en croisière près du terrain.
- v1.31.0 : ressenti de vol et réalisme.
  - Pilotage : inertie de la cellule (vitesses angulaires du 2e ordre, réponse molle à basse
    vitesse, vive à forte pression dynamique) et autorité manuelle d'avion d'arme (≈10°/s en
    tangage, 55°/s en roulis en subsonique, décroissantes avec le Mach).
  - Turbulence physique (bruit filtré façon Dryden) : rafales verticales qui changent l'incidence
    (bosses de facteur de charge), perturbations de roulis et de tangage.
  - Masses d'air turbulentes localisées : thermiques en basse couche, ondes / rotors en aval du
    relief par vent fort, poches de turbulence en air clair entre FL200 et FL500.
  - Décollage : annonces 100 KT, V1, ROTATE (VR selon la masse), POSITIVE RATE ; rotation sans
    effet sous ~120 KEAS ; TAIL STRIKE au-delà de 12° ; effet girouette par vent de travers ;
    joints de piste, levée de la roulette avant, claquement du train, tête poussée à l'accélération.
  - Reconnaissance : objectifs et émetteurs répartis dans le monde entier (Gizeh, Trois-Gorges,
    Baïkonour, Panama, Rotterdam, Uluru, Perito Moreno, Kourou ; sites ELINT Sahara, Gobi,
    Australie, golfe Persique, océan Indien, Groenland).
- v1.31.1 : horizon — zone centrale symétrique autour de l'axe de l'avion (bannières carburant,
  approche, ILS, blocs éphémères centrés sur la maquette et le ruban de cap) ; bandeau « WXR … » retiré
  de l'horizon (le radar météo reste sur le ND, la page SYSTEMES et en rideaux dans l'horizon).
- v1.31.2 : ravitaillement en vol — transfert simultané de JP-7 et d'hydrogène liquide (scramjet) :
  ravitailleur avec 40 t de JP-7 et 16 t de H2 (~1 t/min), deux jauges en contact, bilan JP-7 + H2,
  ravitaillement possible si l'un des deux réservoirs n'est pas plein.
- v1.32.0 : protections et systèmes.
  - AUTO GCAS (récupération automatique avant impact sol) : prédiction remise à plat + ressource
    avec le relief devant ; chevrons convergents puis PULL UP sur l'horizon, déclenchement FLY UP
    (ailes à plat, ressource), protections FCS dépassées jusqu'à 5 g si la loi normale ne suffit
    plus (FCS en loi directe ensuite : avion sauvé). Inhibé train sorti / autoland. Interrupteur
    AUTO GCAS à la console, instruction GCAS ON/OFF.
  - FUEL COOL (FTMS) : carburant refroidi par échangeur à hydrogène liquide + air dynamique (AUTO),
    air dynamique seul (RAM, inefficace au-delà de Mach 3) ou OFF ; fini le FUEL HOT en croisière
    hypersonique normale. Instruction FUELCOOL AUTO/RAM/OFF.
  - Console : nouvelle platine SYSTEMS (AUTO GCAS, FUEL COOL, G LIMIT NORM/HIGH, PITOT HEAT avec
    givrage des sondes s'il est coupé par air froid, NWS GAIN HI/LO) ; instructions GLIM, PITOT, NWS.
  - Horizon façon F/A-18 / Rafale : repères critiques en grosses lettres (FLY UP, PULL UP, OVER G,
    AOA, OVERSPEED, SPEED), fenêtre « ALARME » rouge clignotante et ligne « PANNE » ambre.
- v1.33.0 : reconnexion, moteurs, console, horizon.
  - Incident : l'écran devient noir presque aussitôt, « RECONNEXION EN COURS PAR CANAL D'URGENCE
    (IRIDIUM) » démarre seule (7 s). Réussite la plupart du temps (90 % rupture structurelle, 85 %
    explosion, 75 % missile, 70 % perte électrique, 0 % impact / autodestruction) ; après un échec,
    deux nouveaux essais possibles à chance réduite. Reconnecté : état d'avant l'incident, mode
    dégradé (télémesure, caméra allumée, terminal, manche indisponible) et dégâts selon la cause :
    gouvernes / structure → plus de FCS ; explosion → deux moteurs perdus, FCS disponible ;
    missile → moteurs + hydraulique ; électrique → génératrices, capteurs (caméra) hors tension.
  - Page MOTEURS : tableau turbines G/D (N1, N2, EGT, débit PPH, pression / température d'huile,
    vibrations, tuyère), statoréacteur et scramjet (poussée, débit, parois), entrée d'air
    (température d'arrêt, rendement, rampe, portes), Isp / TSFC, carburant restant.
  - Console FLT CNTRL : SPD BRK (EXT/RET), AUTO TRIM (compensation de la dissymétrie de poussée),
    AP ENGD/DISC.
  - Horizon : colonne TAS / FPA / limite de g / hauteur d'énergie, mémos GCAS OFF, PITOT ICE,
    G LIM HIGH, FUEL COOL OFF.
- v1.33.1 : reconnexion après incident — les dégâts de l'incident ne s'affichent plus comme des
  pannes injectées (« DEGAT » ambre, non commutables, effacés par TOUT REPARER) ; surpression (q
  excessive) : sondes + FCS en loi directe, pilotage par instructions possible (plus de perte totale
  du FCS) ; reprise ~2 s avant l'incident (la dernière trame était déjà irrécupérable) ; autonomie
  de bord : l'AP s'engage (ailes à plat, assiette tenue ou remise en palier) si les gouvernes
  répondent. Instruction d'essai INCIDENT SURPRESSION.
- v1.34.0 : survitesse, consignes pilote, incendie.
  - AUTO RECOVERY SURVITESSE : prédiction de la pression dynamique sur 10 s ; si la courbe atteint
    la rupture (130 kPa), ressource maximale (ailes à plat, 4,8 g au plus, plein réduit,
    aérofreins) avec un braquage plafonné à 95 % de la droite de rupture des gouvernes. Graphe
    sur l'horizon : courbe q(t) dynamique face aux droites LIMITE / RUPTURE (en kPa et KEAS) et
    jauge de braquage face à la rupture. Interrupteur AUTO RECOV (console) commun avec l'Auto-GCAS.
    Les récupérations automatiques plafonnent aussi le g en FBW OVERRIDE.
  - Consignes façon avion de chasse : RELEASE STICK (braquage proche de la rupture des
    charnières), ROLL LEFT / ROLL RIGHT, PULL avec flèches (rouge en alerte, cyan pendant une
    récupération automatique).
  - Incendie : quatre zones (moteurs G/D, baie des chambres, soute H2) avec risques
    d'inflammation (EGT, moteur non confiné, parois / rupture de chambre, fuite H2 sur peau chaude),
    propagation, destruction et explosion ; onglet INCENDIE avec poignées FEU, deux bouteilles,
    boucles de détection, FIRE TEST ; repère FIRE sur l'horizon. Instructions FEU, BTL, INCENDIE.
- v1.35.0 : FMS Darkstar (« DK-FMS ») et MCDU.
  - Onglet MCDU : écran 24 colonnes, touches de ligne, pages INIT, F-PLN, PERF, PROG, FUEL PRED,
    DIR TO ; saisie au clavier (clic sur l'écran, ÉCHAP pour rendre le clavier au vol).
  - SimBrief : identifiant mémorisé, IMPORT OFP (dernier OFP de l'utilisateur, route point par
    point), GENERER SIMBRIEF (page de dispatch pré-remplie dans le navigateur). Le profil vertical
    de l'OFP est remplacé par le profil Darkstar.
  - DARKSTAR DISPATCH : plan calculé (orthodromie, points T/TURB, T/RAM, T/SCRM, T/D), Mach et
    niveau par phase, temps, besoins JP-7 / H2 avec réserves.
  - Guidage NAV sur le plan : poursuite du point actif, séquencement avec anticipation du virage,
    DIRECT TO, insertion / suppression de points (OACI ou coordonnées). Route sur la carte.
  - Instructions : MCDU [INIT|FPLN|PERF|PROG|FUEL|DIR], SIMBRIEF <id>, DISPATCH KPMD PHNL [FL] [M].
- v1.36.0 : VNAV et Mach gérés par le FMS, base d'aéroports étendue.
  - VNAV (par défaut à l'activation du plan) : montée / accélération selon le TBCC (FL350 →
    FL500 → stato armé puis allumé, turbines coupées et entrées fermées à Mach 3, FL580 → FL800,
    scram activé puis allumé), croisière FL / Mach du plan par l'A/THR ; au T/D descente à q
    constant, coupure propre du scram sous Mach 5 et du stato sous Mach 2,6, réouverture des
    entrées et rallumage des turbines, descente finale vers la destination, ATTERRIR à 60 NM.
    Distance de descente recalibrée. Page PERF : VNAV ON/OFF ; instruction VNAV ON/OFF.
    Essai KPMD → PHNL de bout en bout : M6 FL900, posé à Honolulu en 69 min.
  - 69 aéroports ajoutés (Amériques, Europe, Moyen-Orient, Afrique, Asie, Océanie, îles du
    Pacifique, bases : Vandenberg, Beale, Groom Lake, Tonopah, Brize Norton, Wake…) : 96 au total.
- v1.36.1 : SimBrief — la page de génération s'ouvrait avec un type d'avion inconnu (« CONC ») et
  demandait de choisir un avion : type long-courrier valide par défaut (B77W), modifiable dans le
  MCDU (INIT, ligne 4 à droite) ; nouvelle adresse de dispatch SimBrief.
- v1.37.0 : SimBrief IFR.
  - Import : le Pilot ID numérique est envoyé comme « userid » (il était envoyé comme nom
    d'utilisateur : « Unknown UserID »). Nom d'utilisateur ou Pilot ID acceptés.
  - Procédures : tous les points de l'OFP sont gardés ; SID et STAR reconnues (nom de procédure,
    pistes de départ / d'arrivée affichées dans le F-PLN, voie ou procédure de chaque point).
  - VNAV IFR : SID volée aux altitudes prévues par SimBrief (250 kt sous le FL100), profil
    Darkstar en route, descente hypersonique terminée à l'entrée de STAR, STAR volée aux
    altitudes prévues, puis autoland.
- v1.38.0 : plusieurs pistes par aéroport (106 pistes supplémentaires : parallèles et sécantes des
  grands aéroports, lac sec d'Edwards 17/35…). Rendu de toutes les pistes, détection « sur la
  piste » sur chacune. Autoland : piste du plan de vol (SimBrief, numérotation magnétique, L/C/R)
  en priorité, sinon face au vent (> 10 kt), sinon trajet le plus court ; désignation L/C/R
  calculée parmi les parallèles ; plané sans moteur et décollage auto sur n'importe quelle piste.
- v1.38.1 : horizon — tunnel vert d'aide à l'atterrissage retiré. MCDU : l'avion SimBrief accepte
  l'identifiant d'un avion personnalisé (ex. un « Darkstar » créé dans SimBrief).
- v1.38.2 : LNAV — instruction LNAV (ou NAV), touche N : suit le plan de vol FMS actif ; bandeau
  de modes « LNAV <point actif> » ; message clair sans plan actif (direct destination).
- v1.39.0 : MCDU DEPARTURES / ARRIVAL, ILS auto, configuration d'atterrissage par l'opérateur.
  - F-PLN : touche de ligne sur l'aéroport de départ → DEPARTURES (piste, SID, transition) ; sur
    la destination → ARRIVAL (approche ILS par piste avec longueur, course, fréquence ; STAR,
    transition) ; INSERT. Procédures générées (points de sortie / d'entrée N-E-S-O, IAF 15 NM,
    FAF 6 NM) ; la SID / STAR de l'OFP SimBrief est proposée en tête.
  - RAD NAV : ILS de la piste de départ calé automatiquement, puis ILS de destination à 250 NM
    ou au début de descente ; l'approche (LOC / G/S, autoland) utilise la piste calée. Étiquette
    ILS de l'horizon avec indicatif et fréquence.
  - Autoland : train et aérofreins ne sont plus actionnés par l'avion — l'horizon affiche
    GEAR DOWN (G) et SPEED BRAKE EXT / RET (S) ; train non sorti à 500 ft : remise des gaz.
    (Plané d'urgence EMERGENCY OVERRIDE : configuration toujours automatique.)
  - KXTA (Groom Lake) : piste recalée sur l'imagerie satellite (axe 158,7° vrai) + piste parallèle.
- v1.40.0 : croisière jusqu'à Mach 11 et au plafond.
  - MCDU INIT : CRZ FL/MACH jusqu'à Mach 11 ; « MAX/11 » = plafond automatique (FL1210 à Mach 11,
    q = 35 kPa) ; niveau manuel limité au plafond du Mach choisi.
  - VNAV scram : altitude suivant le couloir de pression dynamique (42 kPa en accélération,
    35 kPa en croisière) au lieu de paliers fixes ; en FL MAX, le niveau monte avec le Mach.
  - Distance de descente allongée au-delà de Mach 6 ; prévision H2 selon le Mach.
  - Essai KPMD → EGLL (4686 NM) en MAX/11 : Mach 11,0 au FL1215, posé à Londres en 82 min.
- v1.40.1 : FMS — croisière par défaut MAX / Mach 11 ; l'import SimBrief reprend le réglage
  CRZ FL/MACH du MCDU (il forçait FL950) ; DISPATCH sans niveau = MAX / Mach 11.
- v1.41.0 : ordinateur de bord — carburant et remises des gaz.
  - Réserve d'arrivée : JP-7 de l'approche + deux remises des gaz complètes (1,8 t chacune),
    incluse dans le besoin du plan ; FUEL PRED : « RESERVE 2 REMISES GAZ OK / NON GARANTIE ».
  - Consommations de croisière scram mesurées par Mach (le scram consomme moins par kilomètre à
    haut Mach ; le stato brûle encore du JP-7 sous Mach 7).
  - À l'allumage du scram, le FMS vérifie l'hydrogène : Mach demandé gardé s'il permet
    d'arriver, sinon Mach minimisant la consommation totale (accélération + croisière), sinon
    « DESTINATION HORS D'ATTEINTE — DEROUTEMENT CONSEILLE » ; JP-7 insuffisant pour deux
    remises des gaz : alerte et aéroport le plus proche.
- v1.42.0 : horizon — présentation unifiée des alertes sur le modèle du carré « PANNE » : bloc de
  couleur avec la catégorie (ALARME, PANNE, FEU, GCAS, LIMITE, MANCHE / AUTO, CONFIG, CARBURANT,
  RTB, AAR, TERRAIN, LIAISON, INFO) et message encadré ; mémos à repère de couleur ; cadres à
  angles nets sur tout l'horizon (fini les boîtes arrondies et translucides disparates).
- v1.42.1 : horizon — blocs de données (vent, couloir TBCC, énergie, RWR) en panneaux sombres à
  filet fin au lieu des coins décoratifs ; légende météo arc-en-ciel retirée ; les alertes qui
  clignotent gardent leur texte (atténué) au lieu d'un cadre vide.
- v1.42.2 : FMS — corrections tirées du vol KEDW → LSZH (panne sèche) : rallumage automatique du
  scram après désamorçage au lieu de redescendre au palier du stato ; plus de rallumages du stato
  en boucle pendant la croisière scram ; avant la STAR, descente en pente de 3,5° vers l'altitude
  d'entrée (plus de palier à 7000 ft / 250 kt à 1000 NM de l'arrivée) ; manette reprise à la
  main respectée par le VNAV (plus de « A/THR OFF » en rafale) ; plus de turbulence au-dessus du
  FL600. Rejeu de l'OFP : Mach 11 FL1220, posé à Zurich en 89 min, 21,5 t de JP-7 restantes.
- v1.43.0 : horizon style F-35 (par défaut) — symbologie verte monochrome façon casque (échelle
  d'assiette, maquette, vecteur vitesse, horizon), échelles défilantes remplacées par des valeurs
  encadrées : vitesse KEAS à gauche (consigne au-dessus ; Mach, g, incidence, GS, TAS, g max
  dessous), altitude à droite (consigne ; vario, FL, q, peau, sonde radio R, DA dessous), textes à
  liseré sombre. Instruction HUD STYLE DARKSTAR pour revenir aux échelles, HUD STYLE F35.
- v1.44.0 : horizon style HYBRIDE Darkstar / F-35 (par défaut) — échelles défilantes et blocs de
  données Darkstar, langage visuel F-35 : symbologie et chiffres verts, valeurs encadrées en vert,
  échelles allégées à filet vert discret. HUD STYLE HYBRIDE | F35 | DARKSTAR.
- v1.44.1 : reconnexion — l'avion reprend le dernier état sûr des 6 dernières secondes (facteur
  de charge, pression dynamique, incidence, peau dans les limites) au lieu d'un état fixe 2 s
  avant (souvent déjà en pleine manœuvre : nouvelle rupture aussitôt), vitesses de rotation
  annulées et incidence ramenée ; effet girouette au sol fortement réduit (sortie de piste au
  décollage manuel sans correction).
- v1.45.0 : effets sonores de la station sol et du Darkstar (synthétisés).
  - Interactions : clic sur tout bouton / onglet / touche de ligne, frappe au clavier (terminal
    et MCDU), claquement des interrupteurs de console.
  - Vol : AP engagé (tonalité montante), A/THR déconnecté (double tic), alerte d'altitude à
    1000 ft de la consigne, carillon MINIMUMS, tic de séquencement FMS, souffle des aérofreins,
    moteur hydraulique du train en mouvement, allumage stato / scram, carillon doux répété tant
    qu'un GEAR DOWN / SPEED BRAKE est demandé.
  - Alertes : sonnerie d'incendie, tonalité pulsée Auto-GCAS / récupération survitesse.
  - Liaison : parasites et tonalité descendante à la perte, gazouillis de modem pendant la
    reconnexion (Iridium, poignée de main), trois notes montantes au rétablissement.
- v1.46.0 : effets F-16 / F-35.
  - Voix d'alerte féminine façon « Bitching Betty » (synthèse vocale macOS générée au premier
    lancement puis en cache, rendu radio de cockpit : passe-bande, saturation, clic d'alternat) :
    PULL UP, FLY UP (Auto-GCAS), WARNING, CAUTION, ENGINE FIRE, BINGO, FUEL LOW, OVER G, STALL,
    GEAR / GEAR DOWN, OVERSPEED, ALTITUDE (basse altitude train rentré), MINIMUMS, DATA LINK LOST /
    DATA LINK, LOCK, MISSILE ; file d'attente sans chevauchement, répétition limitée.
  - RWR façon F-16 : « deedle » à chaque nouvel émetteur, tonalité continue d'accrochage,
    warble de tir de missile.
- v1.47.0 : décollage et auto recovery.
  - Guide d'assiette au décollage (anti tail strike) : crochets verts de la cible 10°, chevron
    « V » de la limite de contact arrière 12° (ambre, rouge clignotant à l'approche), barre
    d'assiette courante ; étiquettes ROTATION A xxx KT, ROTATE, ASSIETTE x° / CIBLE / MAX,
    TAIL STRIKE — RELACHER ; voix « Rotate » à VR et « Pitch, pitch » avant le contact.
  - Auto-GCAS / récupération survitesse façon F-16 : chevrons qui se referment sur le vecteur
    vitesse avec décompte, « Break-X » au déclenchement et pendant la ressource, grande flèche
    FLY UP avec facteur de charge, bandeau RECUPERATION EN COURS puis RECUPERATION TERMINEE ;
    voix « Auto recovery », « Fly up » répété, « Recovery complete ».
  - Ressenti du décollement des roues : roulement de piste sonore qui s'arrête net, détente des
    amortisseurs (à-coup de la vue + clac sourd), roues qui ralentissent (vibration résiduelle et
    sifflement descendant).
- v1.48.0 : expérience sol façon DCS (roulage, décollage, atterrissage).
  - Sons : roulage lent (pneus sur béton), grondement de piste qui monte avec la vitesse et
    s'arrête net à l'envol, claquement à chaque joint de dalle, grincement des freins, crissement
    des pneus au toucher (selon la vitesse sol) et impact du train (selon le taux de chute), coup
    lourd de la roulette de nez qui retombe.
  - Ressenti : écrasement des amortisseurs au toucher proportionnel au taux de chute, à-coup de
    la roulette de nez, inclinaison de la tête dans les virages de roulage, tête poussée à
    l'accélération et au freinage, détente des amortisseurs à l'envol.
- v1.48.1 : EMERGENCY OVERRIDE — sans terrain joignable en vol plané mais avec des moteurs :
  déroutement motorisé vers le terrain le plus proche puis autoland (au lieu d'imposer
  l'éjection) ; pendant une urgence, le VNAV du FMS ne pilote plus et l'avion actionne lui-même
  train et aérofreins.
- v1.49.0 : MCDU façon A320 — boîtier gris, 6 touches de ligne de chaque côté avec leurs traits,
  touches DIR / PROG / PERF / INIT / DATA, F-PLN / RAD NAV / FUEL PRED / SEC F-PLN / ATC COMM /
  MCDU MENU, AIRPORT, flèches, BRT / DIM (luminosité), pavé numérique rond (+/-), clavier
  alphabétique (E N S W encadrés), SP, OVFY, CLR — tout est cliquable. Page F-PLN au format
  Airbus : voie au-dessus du point, distance de branche, point vert (actif blanc, temporaire
  jaune), heure UTC estimée, VITESSE/ALTITUDE, ligne DEST / UTC / DIST / EFOB.
- v1.50.0 : données AIRAC de SimBrief dans le FMS / MCDU.
  - Import de l'OFP : cycle AIRAC, terrain de dégagement et sa piste, altitude / niveau de
    transition, METAR / TAF, type et fréquence des balises de la route (VOR, NDB), nom des points,
    vent prévu et MORA ; points TOC / TOD d'avion de ligne ignorés (profil Darkstar).
  - Pistes réelles du départ et de l'arrivée (rapport décollage / atterrissage SimBrief) :
    désignation magnétique, cap vrai, longueur, fréquence ILS. Les pistes du jeu sont réalignées
    sur le cap vrai AIRAC, nommées comme dans l'AIRAC (DEPARTURES / ARRIVAL, autoland) et l'ILS
    calé sur la vraie fréquence.
  - MCDU : page DATA (base active AIRAC, transitions, dégagement, METAR / TAF), RAD NAV avec
    VOR1 / VOR2 calés sur les prochaines balises du plan, PROG avec nom du point, vent prévu et
    MORA.
- v1.51.0 : base de navigation mondiale OurAirports (gratuite, domaine public, mise à jour
  quotidienne) — environ 3700 aérodromes dans le monde avec pistes d'au moins 6000 ft, seuils
  réels (position des deux extrémités), désignations réelles, longueur, largeur, altitude.
  Rendu des pistes, autoland, approche ILS, DEPARTURES / ARRIVAL, recherche du terrain le plus
  proche (urgence, déroutement) sur ces données ; les aérodromes de la liste interne sont
  remplacés par leur version réelle. Téléchargement automatique au premier lancement ; MCDU page
  DATA : base active, base monde (nombre d'aérodromes, date), abonnement GRATUIT, bouton
  <MAJ NAVDATA (dernière version, appliquée au redémarrage) ; instruction NAVDATA. Index spatial
  pour l'aplanissement du relief autour des pistes.
- v1.52.0 : procédures réelles des États-Unis — FAA CIFP (ARINC 424, domaine public, cycle de
  28 jours) : SID, STAR, transitions, approches (ILS / LOC / RNAV) avec contraintes d'altitude et
  vraies fréquences ILS, pour ~2900 aérodromes US, dans DEPARTURES / ARRIVAL du MCDU (procédures
  générées ailleurs dans le monde). Téléchargement du cycle en vigueur avec MAJ NAVDATA (et au
  premier lancement), page DATA : cycle CIFP. Vraies désignations de piste (05R, 28L, 06L…)
  partout : bandeau d'approche, ILS du HUD, marquage peint, messages tour, écran de connexion.
  Carte et ND désencombrées (grands aérodromes en priorité).
- v1.53.0 : horizon — panneau IFR (DEPART : piste, vent, rotation, SID, prochain point, contrainte
  d'altitude et vario requis, altitude de transition ; ARRIVEE : STAR, contraintes, niveau de
  transition, ILS, piste ; APPROCHE : ILS calé, seuil, profil 3° et écart, vario 3°, vent sur la
  piste, minimums, Vapp, remises possibles). Auto recovery : panneau de données (armé : délai, marge
  prévue, temps avant impact ; en cours : étapes AILES A PLAT / RESSOURCE / MONTEE, charge
  commandée et max, pente, vario, hauteur sol, perte d'altitude, q, gouvernes, libération du
  manche ; bilan après la manœuvre). PULL UP inhibé en finale train sorti. Retour aux couleurs
  Darkstar avec l'échelle G. Choix de l'aérodrome (saisie OACI) et de la piste au lancement.
  Plein écran au lancement (F11 : fenêtre). Calage ILS automatique sur la piste face à l'arrivée.
- v1.53.1 : liaison de données sans portée radio ni latence (plus de bascule SATCOM ni de coupure
  selon la distance, plus d'affichage en ms) ; la liaison n'est perdue que sur panne ou dégâts.
- v1.54.0 : horizon Darkstar avec bords noirs (colonne gauche : échelle G + vitesse + bloc Mach / G ;
  colonne droite : altitude + vario), échelle G propre (graduations, triangle, mémoires max/min).
  Infos IFR intégrées à l'horizon sans cadre. FCS plus robuste (charge de charnière admissible
  +50 %, 1,5 s de dépassement toléré avant rupture). Très haute vitesse en air dense (peau
  > 1150 C) : vitres chaudes puis fissurées, vitre avant rompue (centrale aéro perdue), usure
  et surchauffe des moteurs, risque de feu moteurs / baie des chambres / soute H2.
- v1.54.1 : vérification des mises à jour toutes les 5 minutes (1 minute après une erreur).
- v1.54.2 : KXTA (Groom Lake) — piste principale recalée sur l'imagerie satellite haute résolution
  (axe décalé de 32 m et cap 158.7 -> 157.3 vrai) : l'avion apparaît sur l'axe, au seuil réel.
- v1.55.0 : MCDU INIT <VOL D'ESSAI — plan local (départ et retour sur le même terrain : saisi en
  OACI ou le plus proche), piste de départ présélectionnée, SID, zone ESSAI au-delà de la sortie
  de SID, puis enchaînement sur ARRIVAL (piste, STAR, approche) ; croisière FL250 / M0.9
  modifiable ; vol LNAV / VNAV et autoland sur la piste choisie.
- v1.55.1 : horizon — au sol sur une piste, indication façon HUD : désignation (sens de l'avion),
  terrain, longueur (m / ft) et longueur restante devant l'avion (ambre sous 1000 m). KXTA :
  désignations réelles 14L/32R et 14R/32L.
- v1.55.2 : MCDU DEPARTURES / ARRIVAL — aperçu graphique en faible opacité sous le texte : piste
  choisie, toutes les procédures de la piste (pâles) puis la SID / STAR sélectionnée (vert),
  transition (cyan), approche (magenta), points nommés, nord ; INSERT confirme. Instruction
  LSK L1..L6 / R1..R6 (touches de ligne du MCDU).
- v1.55.3 : outil de capture d'essai `scripts/shot.sh` (application de test indépendante, plus
  d'application fantôme laissée ouverte en arrière-plan après les essais).
- v1.55.4 : plus aucune panne injectée automatiquement — l'Auto-GCAS ne bascule plus le FCS en loi
  directe après une ressource à 5 g ; la vitre avant rompue dégrade les données air sans
  enregistrer de panne. Seul l'opérateur injecte les pannes.
- v1.56.0 : atterrissages — effet de sol réaliste (coussin sous une demi-envergure, traînée induite
  réduite), ressenti et son du toucher proportionnels au taux de chute (butter quasi
  imperceptible, posé dur sec), fiche TOUCHDOWN façon HUD (ft/min, BUTTER / TRES DOUX / BON /
  FERME / DUR, g, KEAS, distance au seuil, écart à l'axe). Aérodromes : taxiway parallèle avec
  axe jaune et feux bleus, bretelles avec points d'arrêt, aire de trafic avec postes de
  stationnement (ligne d'entrée, barre d'arrêt, cadre), hangars.
- v1.57.0 : ND façon A320 à la place de la carte (sélecteur ND / CARTE) : modes ARC et ROSE NAV,
  portée 10-640 NM (molette), rose des caps, ligne de foi, losange de route, plan de vol (point TO
  blanc), terrains, trafic, GS / TAS, vent, point TO (relèvement, distance, heure). Escorte de
  chasse (patrouille VIPER, deux F-16 en 3D) au départ jusqu'à l'allumage du stato et à l'arrivée
  après sa coupure, dégagement en finale ; messages radio ; instruction ESCORTE / ESCORTE OFF.
- v1.58.0 : VERSION DEVELOPPEUR (instruction DEV) — fond blanc, barre de menus (FENETRES, CONSOLE,
  DISPOSITION, SIMULATEUR), console dans la barre (plus sur l'horizon), fenêtres déplaçables /
  redimensionnables / refermables : ECRAN, MESSAGES / GCS, TRAIN, ND, MOTEURS, ELEC, PANNEAU DROIT,
  PANNES ; disposition enregistrée. ECRAN à pages : 1 HORIZON (composée), 2 FCS, 3 THERMIQUE,
  4 RECON, 5 SYSTEMES (+ ARMEMENT, DONNEES MOTEUR), 6 INCENDIE, 7 MCDU, CONFIG (canevas et palette
  d'éléments à glisser-déposer pour composer la page 1). DEV PAGE <n>. APU : MASTER / START
  (~35 s), génératrice, prélèvement d'air (démarrage turbines au sol 25 s au lieu de 45 s),
  consommation, arrêt automatique au-dessus du FL350 / Mach 0,9 ; instruction APU ; panneau droit
  (turbines, entrées d'air, stato, scram, APU avec jauges N / EGT).
- v1.58.1 : version développeur — le glisser-déposer depuis la palette (page CONFIG) pose bien
  l'élément au relâchement. Version normale : onglet APU (panneau droit : turbines, entrées d'air,
  stato, scram, APU MASTER / START, GEN, BLEED, jauges N / EGT).
- v1.59.0 : version normale — onglet CONFIG (canevas et palette d'éléments à glisser-déposer,
  composition commune avec la version développeur) et bascule ECRAN PRINCIPAL : PAGE COMPOSEE /
  STANDARD ; en page composée, l'afficheur du cockpit (lunette conservée) affiche les éléments
  choisis à la place de la disposition standard.
- v1.60.0 : version normale — l'écran du cockpit est le même ECRAN à pages que la version
  développeur (1 HORIZON composée, 2 FCS, 3 THERMIQUE, 4 RECON, 5 SYSTEMES + ARMEMENT / DONNEES
  MOTEUR, 6 INCENDIE, 7 MCDU, CONFIG), lunette conservée. Élément HORIZON complet (radar météo,
  ravitaillement, réticule caméra, bandeau d'approche) et nouveaux éléments CARBURANT, CAMERA,
  HSI ; page 1 par défaut = écran standard du cockpit. Page CONSOLE : APU (START / AVAIL, GEN,
  BLEED) dans la platine SYS.
- v1.60.1 : page CONSOLE en deux vues — CONSOLE GAUCHE / CENTRE (platines) et PANNEAU DROIT -
  START / APU : APU MASTER, START (START / AVAIL), GEN, BLEED, cadrans N et EGT ; démarrage moteur
  par moteur (START L / START R) avec source d'air (APU / parc / moulinet) ; check-list de
  démarrage. Instruction PANNEAU DROIT.
- v1.60.2 : version développeur — fenêtre PANNEAU DROIT = panneau droit de la console (START / APU,
  check-list) et nouvelle fenêtre PANNEAU GAUCHE (platines ENGINE/APU, FLT CNTRL, SYS).
- v1.60.3 : clavier — il n'est envoyé au MCDU que si le MCDU est affiché et a le focus (clic sur son
  écran ; clic ailleurs ou Échap le libère). Corrige la version développeur où, après la page MCDU,
  plus aucune touche ne fonctionnait.
- v1.60.4 : panneau droit de la console = APU seul (MASTER, START, GEN, BLEED, cadrans N / EGT,
  check-list APU) ; démarrages moteur gauche / droit retirés.
- v1.61.0 : onglet COMMANDES — toutes les fonctions en boutons lumineux par catégorie
  (AUTOPILOTE / FCU avec sélecteurs CAP, ALT, VITESSE, MACH ; PROPULSION ; CONFIGURATION ;
  CARBURANT ; NAVIGATION / MISSION ; URGENCE ; SIMULATION), mêmes actions que les raccourcis.
  Console d'instructions réservée à la version développeur. Informations de l'horizon (vent,
  RWR, couloir, énergie, carburant) affichées en permanence. Maj+Entrée : l'écran de lancement
  repropose l'appareil, l'aérodrome et la piste (version dev et son conservés).
- v1.61.1 : console d'instructions de nouveau disponible en version normale (ENTREE) ; version
  développeur (future version embarquée) : fenêtre COMMANDES et élément COMMANDES de la page 1 —
  toutes les fonctions utilisables aux boutons, la console restant dans la barre.
- v1.61.2 : COMMANDES — nouveaux boutons : minimums DA (FCU), TEMPS et SON (FCU), SIMBRIEF,
  DISPATCH (terrain le plus proche vers la destination), ROUTE RECON / OFF (NAVIGATION / MISSION),
  EJECTION à double appui et LIAISON / relais DATALINK, SATCOM, SECOURS (URGENCE).
- v1.62.0 : poste pilote (version développeur = version embarquée) — disposition cockpit : RADIO /
  TRANSPONDEUR en haut (COMM1, COMM2, NAV1 calée sur l'ILS, NAV2 : active / attente, permutation,
  réglage MHz / kHz ; transpondeur STNDBY / ON / ALT, IDENT, code), MOTEURS à gauche (3 boutons :
  moteurs simple, données moteur, manette 0-100 %), ECRAN au centre, ELEC à droite ; en bas
  MANETTE (manette des gaz à glisser, levier de train, JETTISON protégé), MESSAGES, SCRAMJET,
  PANNES, MOTEURS / APU / CLIM. Page 8 COMMANDES dans l'écran. Instruction JETTISON.
- v1.63.0 : prototype VUE COCKPIT PILOTE (version développeur, instruction COCKPIT ou menu
  DISPOSITION) : vue extérieure réelle à travers la verrière (montants, reflet), auvent, planche
  de bord et consoles latérales en relief, panneaux réels encastrés dans des lunettes (radio sur
  l'auvent, écran à pages, moteurs, élec, manette / train / jettison, moteurs / APU / clim,
  scramjet), manche.
- v1.63.1 : prototype de vue cockpit pilote retiré (instruction COCKPIT et menu DISPOSITION) ; les
  panneaux du poste pilote restent disponibles en fenêtres dans la version développeur.
- v1.63.2 : écran de lancement — choix du mode SIMULATION / DEVELOPPEUR (retenu pour les lancements
  suivants) ; Maj+Entrée ouvre bien l'écran de choix (la touche n'y valide plus aussitôt la liaison).
- v1.64.0 : démarrage réaliste — arrivée dans l'avion COLD & DARK (écrans éteints) : BATTERIE
  principale (durée limitée ~10 min au sol), puis APU (courant + air), puis turbines (au sol :
  air de l'APU requis) ; l'APU s'arrête tout seul une fois les deux moteurs et leurs
  génératrices en ligne. Interrupteur BATT (panneau droit de la console, COMMANDES > MOTEURS),
  instruction BATT ON / OFF ; pile à combustible réservée au vol ; au sol la liaison passe par
  câble. Page COMMANDES réorganisée en sous-menus (PILOTE AUTO, MOTEURS, CONFIGURATION,
  NAVIGATION, URGENCE / LIAISON, SIMULATION) avec des cartes explicatives. Fenêtre
  MOTEURS / APU / CLIM retirée (panneau droit APU à la place dans la disposition dev).
- v1.64.1 : poste pilote (version dev) — bouton BATTERIE rond (comme le bouton scramjet) : ON / OFF
  et charge, à côté du SCRAMJET.
- v1.65.0 : un seul PANNEAU DROIT réunit les platines ENGINE, FLT CNTRL, SYS et la platine APU
  (BATT, MASTER, START / AVAIL, GEN, BLEED, N, EGT). Version normale : onglet PANNEAU DROIT (ex-CONSOLE),
  onglet APU retiré. Version dev : fenêtre PANNEAU DROIT unique (PANNEAU GAUCHE retiré), réduite
  proprement à la taille de la fenêtre (dessin et clics mis à l'échelle).
- v1.66.0 : centrale inertielle (INS) — platine INS dans le PANNEAU DROIT : sélecteur rotatif
  OFF / ATT / ALIGN / NAV, voyants PWR, STAB, ATT, HDG, NAV RDY, FAULT et barre d'alignement.
  ALIGN (au sol, avion immobile) : 1 STABILISATION (~25 s) -> horizon disponible, 2 GYROCOMPAS
  (~2 min) -> cap, NAV RDY puis NAV. Mouvement pendant l'alignement : ALIGN FAULT, reprise à zéro.
  ATT : horizon seul en 15 s (secours). Sans INS : drapeaux rouges ATT (horizon masqué) et HDG sur
  le PFD, pilote automatique déconnecté. Perte d'alimentation : plate-forme arrêtée. Cold & dark :
  INS sur OFF. Cartes INS dans COMMANDES > NAVIGATION, instruction INS OFF/ATT/ALIGN/NAV.
- v1.66.1 : INS non stabilisée -> horizon entièrement noir (plus de bandeaux vitesse / altitude /
  cap), seulement le drapeau ATT et l'avancement ; ND vide avec drapeaux HDG / MAP jusqu'au cap INS.
- v1.67.0 : nouvelle page COMMANDES — assistant de vol : bandeau de PHASE (cold & dark, mise en
  route, roulage, décollage, montée, croisière, descente, approche) et carte PROCHAINE ACTION qui
  propose l'étape logique suivante (batterie, INS, APU, turbines, décollage, train, stato, scram,
  atterrissage…) avec un bouton EXECUTER. Rail d'icônes des sous-menus, cartes à interrupteur,
  grille adaptée à la taille (mode compact pour les petites cases, défilement à la molette).
  CONFIG : éléments CMD PILOTE AUTO / MOTEURS / CONFIGURATION / NAVIGATION / URGENCE / SIMULATION
  pour afficher un seul sous-menu sur l'écran.
- v1.68.0 : commandes de vol au clavier (AZERTY) — Z/S tangage, Q/D roulis, A/E palonnier
  (QWERTY : W/S, A/D, Q/E) ; flèches toujours actives pour tangage / roulis. Palonnier séparé du
  roulis : lacet seul en vol (dérives), roue avant au sol (le manche ne dirige plus au sol).
  Aérofreins déplacés sur K, accélération du temps sur H. Lettres ignorées pendant une saisie.
  Minimums : sans décision (CONTINUE) à la DA, remise des gaz automatique. Vecteur vitesse bloqué
  au bord de l'horizon (pointillé ambre en butée) au lieu de sortir de l'écran.
- v1.68.1 : pilote automatique — montée / descente à vitesse verticale régulière : la vitesse
  verticale commandée varie linéairement (rampe ~0,15 g) et la mise en palier suit un profil à
  décélération constante, proportionnel tout près de l'altitude. Relever la consigne d'altitude
  pendant la montée ne provoque plus de mise en palier puis de cabré à chaque incrément.
- v1.69.0 : décision aux minimums (CONTINUE / GO AROUND) affichée sur l'horizon dans toutes les
  versions (dev, composition de la page 1) ; T/D : seul le bloc d'arrivée final du plan compte
  comme STAR (plafonné à 300 NM) — un point de procédure au milieu de la route faisait descendre
  ~1000 NM trop tôt (vol KLAX-LFBD). Boutons-poussoirs MASTER WARNING / MASTER CAUTION (fenêtre
  dédiée en dev, barre du haut en normal) pour acquitter, à la place de la touche Espace ; les
  pannes du panneau d'annonciateurs allument désormais MASTER CAUTION / WARNING.
- v1.69.1 : boutons MASTER WARNING / MASTER CAUTION reproduits d'après le bouton réel : boîtier
  noir mat, deux vis cruciformes, poussoir en relief gris foncé, légende gravée « MASTER / CAUTION
  / PRESS TO RESET » qui s'éclaire en ambre (rouge clignotant pour WARNING), enfoncement à l'appui.
- v1.69.2 : version normale — boutons MASTER WARNING / MASTER CAUTION (modèle réel) dans l'auvent
  de l'écran principal, à la place des voyants plats de la barre du haut.
- v1.69.3 : plus aucun feu spontané — un feu n'a plus que des causes réelles (panne injectée par
  l'opérateur, EGT excessive, surchauffe de peau / parois, fuite H2) ; risque de fond supprimé.
- v1.69.4 : page 9 OVERRIDE (interrupteurs gardés ENGINE / FBW OVERRIDE) de retour dans l'écran
  principal (versions normale et dev) et élément OVERRIDE dans la palette CONFIG.
- v1.69.5 : page OVERRIDE refaite — interrupteurs gardés réalistes (platine vissée, levier
  métallique, capot rouge à bord rayé jaune / noir), manœuvre en deux temps (lever le capot puis
  basculer dans les 6 s), voyant ON / OFF et explication par interrupteur, bandeau « PROTECTIONS
  REDUITES » quand une protection est inhibée, bloc d'état en jauges (chambres, FADEC, manette,
  poussée effective, santé des chambres). Grille adaptée à la taille de l'écran.
- v1.69.6 : page INCENDIE refaite — synoptique de l'avion vu de dessus (soute H2, chambres,
  nacelles colorées selon l'état, clic = poignée), procédure guidée (étapes cochées au fur et à
  mesure, attente de 10 s après BTL 1, compte à rebours avant destruction), poignées FIRE en T
  réalistes (voyant dans la poignée, tige visible quand tirée), bouteilles d'agent dessinées avec
  manomètre et bouton DISCH (armé seulement poignée tirée), boucles de détection A / B, FIRE TEST.
- v1.69.7 : page SYSTEMES réorganisée — bandeau de synthèse (SYSTEMES NOMINAUX ou liste des
  anomalies : HYD, BUS ESS, GEN, E BAY, turbines, scram, entrées d'air, thermique, CG, vidange),
  sections encadrées et titrées (servitudes, structure / thermique, propulsion, carburant, radar
  météo / centrage), disposition adaptée (large en colonnes, étroite en grille), jauges CG / AoA
  horizontales avec plage normale ; en-têtes du tableau propulsion lisibles.
- v1.69.8 : interrupteur BATT retiré de la platine APU du PANNEAU DROIT (batterie : bouton rond
  BATT du poste en dev, COMMANDES > MOTEURS, PROCHAINE ACTION ou instruction BATT ON / OFF).
- v1.70.0 : enveloppe structurale calculée — g de rupture selon la masse (5,5 g à la masse maximale
  82 t, jusqu'à 7 g à vide) et la température de structure (pleine résistance jusqu'à 500 °C, 60 % à
  1400 °C) ; rupture négative à 45 %. Auto-GCAS et auto recovery survitesse tirent à 90 % de cette
  limite calculée (au lieu de 4,8 g fixes), limiteur de g corrigé par le g mesuré (pas de
  dépassement) ; la loi normale ne dépasse jamais cette marge. Graphe ENVELOPPE STRUCTURALE sur la
  page FCS (rupture et cible recovery en fonction de la température, masse actuelle / maximale,
  point actuel). Message de rupture avec la limite calculée.
- v1.70.1 : Auto-GCAS (analyse du crash du 15/11, split-S sur le dos) — remise à plat DÉCHARGÉE
  (~0,3 g pendant le roulis, ressource seulement ailes presque à plat) au lieu de tirer sur le dos,
  prédiction qui tient compte du piqué en train de se creuser (déclenchement plus tôt), limiteur de
  g qui intègre l'effet de sol (plus de dépassement près du sol). Test du scénario du vol.
- v1.71.0 : calage altimétrique automatique et stable — QNH réel (pression mer de la météo réelle,
  1013 en météo simulée) du terrain d'arrivée (60 NM), du terrain proche (40 NM) ou du point survolé ;
  le calage ne change que si l'écart ≥ 1 hPa persiste 20 s (pas de fluctuation). STD automatique au-
  dessus de l'altitude de transition, retour au QNH sous le niveau de transition (valeurs SimBrief,
  sinon 18 000 ft). Affichage PFD : « QNH 1018 AUTO » ou « FL093 STD ». FLY UP affiche le g calculé.
- v1.71.1 : Auto-GCAS de dernier instant — déclenchement seulement quand la récupération deviendrait
  impossible (marge calculée avec le g réellement atteignable : limite structurale, autorité en
  tangage, portance max ; garde au sol ~150-300 ft), jamais quand le pilote se dégage lui-même
  (ailes à plat, ressource en cours, trajectoire qui passe). Toute récupération tire à la limite
  calculée. Tests : ressource pilote respectée, split-S du 15/11, paraboles d'essai (limite de casse
  structure / FCS par vitesse, avec et sans roulis ; loi normale jamais en casse).
- v1.72.0 : le MCDU (style Airbus) devient le DMC — DARKSTAR MISSION COMPUTER : écran tactile en
  verre noir au cadre chanfreiné, onglets de pages tactiles (MSN, FPLN, DIR, PROG, PERF, FUEL, NAV,
  DATA), touches de ligne intégrées au bord de l'écran (chevrons), bandeau titre avec cap / niveau,
  clavier plat anguleux (pavé numérique, défilement, DEST, CLR, SP, alphabétique) ; touches Airbus
  sans objet retirées (SEC F-PLN, ATC COMM, OVFY, MCDU MENU). Pages et fonctions inchangées.
- v1.72.1 : DMC au style moderne et sobre (avionique actuelle) : gris neutres, coins légèrement
  arrondis, touches grises à légende blanche, accent bleu discret pour la page active, DEST / CLR en
  ambre ; fin des liserés cyan lumineux.
- v1.72.2 : DMC dimensionné pour l'écran — disposition paysage dans l'écran large de la vue réelle
  (version dev) : écran du DMC à gauche sur toute la hauteur, clavier à droite (numérique + fonctions
  au-dessus, lettres en dessous) ; portrait étiré sur toute la hauteur ailleurs ; touches, légendes et
  onglets à l'échelle de la place disponible.
- v1.73.0 : style moderne et sobre sur toute l'interface (comme le DMC) — gris neutres au lieu des
  bleus nuit, accent unique bleu discret (onglet actif, sélection, prochaine action), coins moins
  arrondis, titres de panneaux simples avec filet ; onglets, barre du haut, écran à pages, page
  COMMANDES harmonisés ; version dev : fond blanc conservé, menus et listes déroulantes modernisés.
  Couleurs d'instruments (vert / cyan / ambre / magenta) inchangées.
- v1.74.0 : DMC refait dans l'esprit Darkstar — menus MSN (mission), ROUTE, DIR, PROFIL, ENERGIE
  (JP-7 / H2), NAV (avec l'état de l'INS), PERF (propulsion), DATA ; nouvelle page PROFIL graphique
  (profil vertical de la route coloré par mode : turbines, stato, scram, descente à q constant ;
  Mach prévus, T/D, position de l'avion, progression). Page MSN : OFP SimBrief en un clic — sans
  route, importe le dernier OFP ; avec route DEP/DEST, ouvre la génération pré-remplie (indicatif
  DKS, type de base B77W) et importe automatiquement le nouvel OFP dès sa publication ; bouton
  GENERER retiré ; type affiché DKS (B77W en réalité pour SimBrief). Instruction DMC <PAGE>.
- v1.75.0 : DMC MSN — deux boutons : IMPORT OFP (dernier OFP) et GENERER OFP (génération SimBrief
  pré-remplie puis import automatique du nouvel OFP). Bloc moteur : un seul bouton qui fait défiler
  les pages (NACELLES, DONNEES MOTEUR, MANETTE, repères de position). Nacelles animées : volet de
  répartition d'entrée sur vérin qui bascule entre veine turbine et conduit stato / scram (suit la
  course réelle des portes, ambre pendant la transition, pourcentage), écoulement d'air dévié vers
  la turbine ou le conduit, gorge variable du conduit qui se resserre au passage en scram.
- v1.76.0 : nouvelle page VUE EN COUPE TBCC dans le bloc moteur (l'écran moteurs du Darkstar de Top
  Gun reste l'affichage principal) — coupe technique du moteur combiné : coque titane sombre,
  entrée à rampes et volet de répartition sur vérin, compresseur et turbine en étages d'aubes qui
  scintillent avec le régime, chambre, post-combustion, conduit stato / scram avec isolateur, train
  de chocs, gorge variable et mâts d'injection, flamme subsonique ou nappes supersoniques, parois qui
  rougeoient, tuyère éclairée, panache et losanges de choc, annotations ; valeurs des deux moteurs.
  Pages du bloc moteur : NACELLES, VUE EN COUPE TBCC, DONNEES MOTEUR, MANETTE.
- v1.76.1 : écran moteurs fusionné — disposition et repères de l'écran du Darkstar de Top Gun (deux
  nacelles L / R, FWD / AFT, GEN ON/OFF, RPM, EGT et CIT en °F, DOORS, repères orange des lèvres
  d'entrée, tuyère et post-combustion, pastille STATO / SCRAM) sur le rendu en coupe réaliste
  (titane sombre, étages d'aubes, chambre, conduit stato / scram, volet animé, train de chocs, gorge
  variable, flammes, panache). La page séparée VUE EN COUPE est retirée (intégrée).
- v1.76.2 : bloc moteur — libellés RPM et DOORS agrandis et lisibles même en petite fenêtre,
  RPM placé au-dessus de sa valeur, FWD / AFT en double retirés.
- v1.77.0 : DMC entièrement réagencé — en-tête d'état (FL, cap, Mach, INS, luminosité) ; rail de
  rubriques à icônes (MISSION, ROUTE, DIRECT, PROFIL, ENERGIE, NAV, PERF, DONNEES), vertical à gauche
  en paysage, horizontal en portrait ; contenu en cartes cliquables (moitié gauche / droite =
  touches de ligne, libellé discret + valeur lisible, actions en boutons fléchés) ; champ de saisie
  dédié avec CLR ; clavier repensé (rangée de fonctions, lettres en grand, pavé numérique 7-8-9).
- v1.77.1 : vol d'essai — sélecteur LOI FCS HIGH / LOW SPEED (DMC MISSION, à droite de VOL D'ESSAI ;
  instruction FCS LOW / HIGH / SPEED) : LOW SPEED relève la limite de g de la loi jusqu'à 90 % de la
  rupture calculée sous Mach 1,5 (au lieu de 3-4 g) ; page FCS « LOI ESSAI LOW / HIGH SPEED ». Test
  des g atteignables à 300 / 350 / 450 KEAS (lourd / léger) : à basse vitesse le g reste limité par
  l'autorité des élevons (~10 °/s de tangage) et la portance, pas par la loi.
- v1.77.2 : HUD en vol d'essai — bandeau permanent « ESSAI » (loi HIGH / LOW SPEED, g actuel / g max
  autorisé, barre de g jusqu'à la rupture calculée, couleur selon la marge) et WARNING clignotant
  pendant 6 s au passage HIGH <-> LOW SPEED (avec le g max), signal sonore. Instruction
  VOL ESSAI [OACI] (comme DMC MISSION > <VOL D'ESSAI).
- v1.77.3 : gouvernes plus réalistes — le braquage d'élevons nécessaire dépend de l'incidence
  demandée et de la pression dynamique (faible à forte q, important à basse vitesse) au lieu d'être
  fixe pour une vitesse de tangage donnée ; vol d'essai LOW SPEED : autorité de tangage 16 °/s. La
  loi LOW SPEED atteint désormais sa limite (90 % de la rupture calculée) : ~5 g à 82 t, ~6,3 g à
  30 t dès 350-450 KEAS (avant : plafond ~4,2-5,2 g par l'autorité de tangage).
- v1.77.4 : Auto-GCAS — aérofreins sortis et manette réduite en piqué rapide (> 380 KEAS, pente
  < -8°) pour réduire le rayon de ressource, rentrés quand la pente remonte, sous 300 KEAS, à la
  fin de la récupération ou si l'Auto-GCAS est coupé (la récupération survitesse les utilisait
  déjà). Split-S du 15/11 : passage à 2430 ft du sol au lieu de 920 ft.
- v1.78.0 : vol d'essai LOW SPEED — protections de rupture désactivées (facteur de charge et charge
  des gouvernes libres jusqu'à la casse réelle : ~5,5 g plein, ~7 g léger), bandeau HUD « PROT
  RUPTURE OFF » et alerte OVER-G au-delà de 90 % de la rupture. Casse structurale / des gouvernes :
  la liaison et la télémesure restent, les FCS sont perdus (manche, AP, récupérations sans effet),
  voilure endommagée, vrille divergente jusqu'à l'impact ; alarme FCS LOST, bandeau « FCS PERDUS —
  AVION INCONTROLABLE — EJECTION ». Instruction RUPTURE (panne injectée).
- v1.79.0 : vol d'essai LOW SPEED — protection de DERNIERE LIMITE : g prédit 0,25 s en avant ; si la
  rupture va être atteinte et que le pilote tire encore, le FCS prend le manche, tient l'avion juste
  sous le seuil puis rend la main une fois stable (1 s) ou dès que le manche est relâché. Seuil
  réglable (95 % de la rupture par défaut, 90-100 % ou OFF) : DMC MISSION > DERNIERE LIMITE ou
  FCS SEUIL n / OFF. HUD : seuil dans le bandeau ESSAI, repère ambre sur la barre de g, alerte
  « LIMITE RUPTURE — MANCHE PRIS PAR LE FCS ». Manche à fond : ~5,0 g plein, ~6,3 g léger, sans casse.
- v1.79.1 : protection de dernière limite au dernier moment — plus d'anticipation : le pilote va
  librement jusqu'au seuil, le FCS reprend le manche seulement au dépassement (tenue au seuil, main
  rendue 0,3 s après le retour sous le seuil ou au relâché du manche) ; seule sécurité anticipée :
  g qui atteindrait la rupture dans les 0,08 s. Dépassement du seuil ~0,1 g, jamais de casse.
- v1.80.0 : horizon — bande vitesse en KT (KEAS) ou en MACH (bouton KT / M au-dessus de la bande,
  instruction VITESSE KT / MACH) ; échelles réglables par clic sur la bande ou par instruction :
  vitesse +/-75, 150, 300 kt (Mach +/-0,5, 1, 2 ; ECHELLE VITESSE 150/300/600), altitude +/-500,
  1000, 2500, 5000 ft (ECHELLE ALT 1000/2000/5000/10000) ; graduations adaptées, repères (limite q,
  VLE, basse vitesse, VAPP, consigne A/THR, tendance) convertis dans l'unité choisie.
- v1.80.1 : structure — 8 g supportés jusqu'à 60 t (masse de dimensionnement), puis
  proportionnellement moins (≈ 5,9 g à 82 t), réduction thermique inchangée ; recovery et dernière
  limite à 90-95 % (jusqu'à 7,2-7,6 g léger). Horizon : tendance de vitesse en flèche épaisse avec
  la valeur prévue à +10 s, ambre en surrégime ENG OVRD (la poussée sature à ~131 % au-delà de
  ~160 % de manette : la tendance croît de 12 à 50 % selon le régime).
- v1.81.0 : version dev — préréglages de poste DEPART (panneau droit APU / INS pleine hauteur,
  batterie, moteurs, radio ; écran : horizon + COMMANDES MOTEURS, ND, train, carburant), VOL (moteurs,
  élec, scram, pannes ; écran : horizon, synoptique systèmes, ND, carburant) et ARRIVEE (ND en
  fenêtre, radio, manette / train, pannes ; écran : horizon, HSI, COMMANDES PILOTE AUTO, train,
  carburant). Menu DISPOSITION > PRESET… ou instruction PRESET DEPART / VOL / ARRIVEE ; PRESET AUTO :
  changement automatique selon la phase de vol (sol / montée initiale, croisière, approche).
- v1.81.1 : préréglages DEPART / VOL / ARRIVEE refaits pour un écran 14 pouces — fenêtre ECRAN au
  centre (60 % x 78 %), horizon sur les trois quarts de l'écran, trois cases utiles en dessous ;
  colonnes latérales (moteurs, manette, panneau droit / élec / pannes / ND) et bandeau bas
  (messages, batterie, scram, radio, MASTER) sans recouvrement.
- v1.82.0 : mécanique de vol — looping et passage par la verticale possibles (plus de blocage de
  la pente à +/-86° : au-delà de 90° la trajectoire continue sur le dos, cap retourné, incidence
  conservée) ; assiette du fuselage cohérente avec la trajectoire en 3D (incidence dans le plan de
  portance incliné : sur le dos le nez est à l'intérieur de la boucle) pour l'horizon, l'échelle
  d'assiette et la vision synthétique. Test : looping complet en 27 s, retour au cap initial.
  Préréglages dev : horizon sur tout l'écran central (~66 % x 85 %), colonnes fines, bandeau bas.
- v1.82.1 : préréglages dev — ECRAN large à gauche (74 % x 86 %), horizon sur 64 % de l'écran et
  trois grandes cases en dessous ; fenêtres redondantes retirées (MOTEURS, ELEC : dans les pages de
  l'écran) ; une colonne à droite et un bandeau bas avec seulement l'utile : DEPART (panneau droit,
  batterie, manette, messages, MASTER), VOL (pannes, manette, scram, MASTER, messages), ARRIVEE
  (ND, manette, MASTER, radio, messages).
- v1.83.0 : trafic aérien civil (A320, 737, 777, A350, 787, E175, 747F, Citation ; indicatifs de
  compagnies, origine / destination) et militaire (F-16, F-35, F-22, F/A-18, KC-135 et E-3 en
  hippodrome, C-17, U-2, RQ-4, appareil non identifié) dans 80 NM, sur le ND (losanges, couleur IFF,
  altitude relative, tendance). Mode A/A (F1 / instruction AA / COMMANDES > NAVIGATION) : trafic
  sur l'horizon, clic sur un symbole pour verrouiller ; LOCK (F2, cible suivante devant l'avion ou
  LOCK <INDICATIF>), UNLOCK (F3) : cadre de désignation, repère de direction hors champ, fiche de la
  cible (type, IFF, transpondeur, exploitant et mission, FL et vario, vitesse / Mach / cap,
  distance, relèvement, altitude relative, rapprochement, aspect HOT / FLANC / COLD, route).
  Commandes de vol : en loi normale, manche au neutre, la pente de trajectoire est tenue
  (compensation de la gravité et de la charge en virage).
- v1.84.0 : page LOCK (onglet LOCK, page écran LOCK, élément CONFIG) — situation tactique façon
  datalink vue de dessus (portée 10/20/40/80 NM, cercles, contacts par IFF avec vecteur vitesse
  1 min, indicatif, niveau), liste des contacts par distance, fiche de la cible ; verrouillage au
  clic (souris = doigt) sur la page ou sur l'horizon. Radar réaliste : équation radar (portée en
  SER^1/4 : F-22 ~10 NM, F-35 ~15 NM, F-16 ~59 NM, 777 ~158 NM), volume +/-60° x +/-30°, balayage
  RWS 2 s avec probabilité de détection, creux Doppler en visée basse (vitesse radiale sol
  < 60 kt), mémoire de piste 8 s, STT (verrouillage) seulement sur piste radar, rupture après 2 s
  hors antenne (+/-70°), hors portée ou en creux Doppler (« LOCK PERDU — NOTCH ») ; contacts ADS-B
  (civils) et Link 16 (amis, pistes AWACS) affichés pâles, non verrouillables.
- v1.85.0 : radar et capteurs réalistes, suite. SER selon l'aspect (chasseur x5 de flanc, furtif à
  pics de flanc x31 et d'arrière x11) ; horizon radar (terre 4/3) et masquage par le relief (tuiles
  d'altitude) ; brouilleur d'autoprotection des hostiles (strobe « J » angle seul sur la page LOCK
  jusqu'au burn-through, J/S ∝ R²/SER) ; hostile verrouillé en STT : alerte, mise en travers,
  descente, paillettes (rupture du lock) ; IFF (F4 / instruction IFF / auto au verrouillage) :
  réponse en 1.5 s, MODE 5 ami, MODE 3/C/S civil (code, indicatif), sans réponse = INCONNU ; avant
  identification la piste est « TRK nn », type inconnu. Pistes estimées (jamais la vérité) : bruit de
  mesure distance / angle, altitude par site radar ou Mode C, extrapolation, fusion ADS-B (1 Hz),
  radar, Link 16 (4 s). Modes RWS (+/-60°, 2 s, détections brutes sans vitesse) et TWS (+/-30°,
  1 s, 10 pistes avec cap et vitesse, cible non alertée).
- v1.86.0 : poursuite sur brouilleur (HOJ) : LOCK ou clic sur le strobe « J » = verrouillage angle
  seul (cadre barré HOJ sur l'horizon, strobe plein, fiche « DIST -- HOJ ANGLE SEUL » avec
  relèvement et site), passage automatique en STT au burn-through (distance mesurée), insensible
  aux paillettes. Fausses alarmes radar (seuil CFAR franchi par le bruit : ~0.25 par cadre en RWS,
  0.15 en TWS) : plots isolés (petite croix, « PLOT » dans la liste), jamais confirmés, effacés
  après 8 s ; confirmation des pistes à 2 détections ; LOCK auto ne choisit que des pistes
  confirmées ; verrouillage forcé sur un plot = « LOCK PERDU — PAS DE RETOUR RADAR ».
- v1.87.0 : télémétrie passive en poursuite sur brouilleur (TMA, relèvements seuls) : relèvements
  HOJ à 2 Hz sur 90 s, cible supposée à vitesse constante, recherche de la distance le long de la
  visée (décalage latéral et vitesse cible par moindres carrés pondérés, a priori de vitesse),
  incertitude 1 sigma par le coût angulaire. En ligne droite la distance est inobservable
  (« ZIGZAG +/-45 POUR TMA ») ; après un zigzag, distance et piste estimées (essai : 71.5 +/-4.2 NM
  pour 68.6 NM réels). Page LOCK : segment +/-1 sigma et losange sur le strobe (vert quand
  l'incertitude < 25 %), fiche « DIST xx NM +/-yy TMA ».
- v1.87.1 : correctif tangage (impossible de baisser le nez vers Mach 1-2). Limiteur de piqué
  calculé (ressource à n disponible, q qui doit rester < 90 % de la limite en descendant) au lieu
  d'une butée fixe selon le Mach (-10 à -13° vers Mach 1-2) ; incidence négative limitée par -2 g
  (au plus -12°, -4° statoréacteur allumé) au lieu de -5° ; tenue de trajectoire manche au neutre :
  la consigne intègre l'ordre du manche (impulsions clavier efficaces) et n'est plus mémorisée
  pendant une récupération Auto-GCAS ni sous AP.
- v1.88.0 : A/A complété. Cible verrouillée : plus de fenêtre sur l'horizon, infos qui défilent
  une à une au-dessus du cadre LOCK (indicatif / IFF, type, distance et VC, niveau, vitesse / Mach /
  cap, aspect, source et état radar) avec points de progression ; échelle de distance avec repère
  et VC, point d'interception (cap de collision) et TTI, portée visuelle, alerte COLLISION - BREAK,
  angle hors nez (ATA) hors champ. Modes ACM (F5 / ACM BORE|VS|OFF) : cercle de 3° dans l'axe ou
  bande verticale -2/+40°, verrouillage automatique < 10 NM. Menaces aériennes au RWR : radar de
  bord hostile en veille (45 NM) et accrochage (25 NM, poursuite vers nous). Échos parasites à
  basse altitude : multitrajet (F = |1 + rho e^(i phi)|, évanouissements, altitude radar entachée),
  véhicules au sol passant le filtre Doppler classés GMT et exclus du LOCK auto. Modèles 3D du
  trafic aux dimensions réelles (A320, 737, E175, 777, A350, 787, 747 à bosse, Citation à
  empennage en T, KC-135, E-3 à radôme, C-17 aile haute, U-2, RQ-4 en V, F-16, F-35, F-22, F/A-18,
  Flanker). Instruction TRAFIC <TYPE> [NM] (essais). Page PANNES : injection retirée, état des
  systèmes en lecture seule. Correctif v1.87.1 inclus (tangage supersonique).
- v1.89.0 : AP FORMATION (ailier de la cible verrouillée, police du ciel) : FORMATION
  POLICE|GAUCHE|DROITE|TRAIL|OFF (COMMANDES > TRAFIC / AIR-AIR). Postes : POLICE (à gauche du poste
  de pilotage, légèrement devant et au-dessus, procédure OACI), échelon gauche / droite, trail 1 NM.
  Ralliement, jonction, en position (bandeau AV / LAT / VERT), anticipation des virages du leader,
  auto-manette vive et aérofreins, suivi optique EO/IR à moins de 1 NM (lock gardé), dégagement
  automatique si séparation insuffisante, « LEADER TROP LENT » sous notre vitesse minimale de
  manœuvre. Identification visuelle à 0.6 NM. SIGNAL : balancement des ailes, l'avion civil répond
  et suit nos consignes (ESCORTE CAP n / ESCORTE ALT n | FL n) ; un hostile ne répond pas.
- v1.90.0 : verrouillage corrigé et complété. Piste radar fraîche sur la durée d'un balayage
  (2.6 s au lieu de 1 s : la moitié des avions passaient « en mémoire » et n'étaient pas
  verrouillables). LOCK sur tout contact connu (ADS-B, Link 16, mémoire, plot) : antenne pointée,
  accrochage si la cible est détectable, sinon raison (antenne, portée, notch, masque, pas de
  retour) ; LOCK auto essaie chaque contact. Le lock ne donne que l'IFF (répond / ne répond pas) :
  le type n'est plus révélé par l'ADS-B ni le Mode S. Caméra EO/IR (page LOCK, vue en direct de la
  cible) et PHOTO (F6 / bouton) : identification du type à 24 px sur la dimension critique
  (critère de Johnson, A320 vers 16 NM), immatriculation / indicatif à 120 px, sinon distance de
  rapprochement indiquée. Hostiles : tirs R-77 (radar, 4-20 NM) et R-73 (IR, < 4 NM) quand ils
  nous accrochent ; autodirecteur radar leurré par le notch (vitesse radiale < 45 m/s en visée
  basse) ; RWR « AIR LOCK » avec conduite à tenir (notch au cap calculé, menace à 3H/9H,
  descendre, paillettes ; IR : leurres et virage serré ; loin : fuite dos à la menace). Rejointe :
  cap d'interception vers un point de retard derrière le poste, surcroît de vitesse jusqu'à
  +390 kt, rejointe aussi depuis l'avant du leader, bandeau CAP / VITESSE / TTI. VID corrigée
  (plus d'identification des échos de sol).
- v1.91.0 : suite capteurs et guerre électronique façon F-35 / EA-18G. AESA : émission ou SILENCE
  (capteurs passifs seuls, F9), forme d'onde LPI (lock non perçu au-delà de 15 NM : pas de
  réaction adverse), RAID (F7 : résolution x4 autour du lock, les patrouilles serrées de Flanker
  ne font qu'un écho sinon). NCTR : identification radar non coopérative (aubes de réacteur, de
  face < 30 NM, 3 s). ESM (ALQ-218) : radars de bord entendus (N001, APG-68/79, APY-2, radars
  météo des avions de ligne ; F-22/F-35 LPI à 12 NM seulement), relèvement 1°, distance par
  l'amplitude puis géolocalisation par manœuvre (TMA par moindres carrés angulaires), pistes ESM
  sans émettre. DAS : infrarouge 360° (post-combustion x2), départs de missiles annoncés (heure,
  distance). JAM (F8, = ECM) : les radars adverses ne nous accrochent qu'au burn-through 8 NM
  (au lieu de 26 NM, SER 0.1 m²) mais nous entendent et viennent vers nous. Classement HOSTILE
  (preuve ESM / RWR / NCTR sans IFF ami). Page LOCK « fusion capteurs » : barre des capteurs,
  WEZ R-77 / R-73 des hostiles, lignes et ellipses ESM, repères IR du DAS, missiles en vol et
  temps avant impact, fiche de piste avec qualité TQ et capteurs contributeurs, NCTR, émetteur,
  menace (« DANS SA ZONE DE TIR »). Patrouilles hostiles de deux appareils. TMA corrigée
  (relèvements dans le repère local, Gauss-Newton) : HOJ et ESM plus précis.
- v1.92.0 : autoprotection et police du ciel complète. CMDS : programmes P1 radar (paillettes de
  8 s à 0.3 s avant impact, 1 salve/s) et P2 IR (leurres de 5 s, toutes les 0.6 s), alertes
  CHAFF / FLARES BAS, efficacité par salve réaliste (6 % hors travers, 36 % en travers, 15 % IR).
  Repère d'esquive sur l'horizon : flèche de virage vers le cap recommandé (notch : missile à
  3H/9H ; IR : virage serré vers le missile ; fuite dos à la menace), consigne DESCENDRE.
  EVASION AUTO : l'AP exécute l'esquive en performances maximales (notch à vitesse constante en
  descente, ou virage serré poussée réduite) puis rend la main. Police du ciel (QRA) : alerte CDC
  (trafic sans transpondeur ou 7600, sans radio, NORDO ou non coopératif), guidage CDC toutes les
  30 s, procédure OACI en 8 étapes (contact, IFF, rejointe poste police, identification type +
  immatriculation, APPEL 121.5, SIGNAL suivez-moi, DEROUTER <OACI> vers un terrain, posé ou
  LIBERER) avec liste d'étapes sur la page LOCK et étape suivante sur l'horizon, avion dérouté
  qui descend sur un plan de 3° et se pose, RAPPORT au CDC (identité, coopération, issue, durée).
- v1.93.0 : limites de la police du ciel levées. Escorte d'un avion plus lent que notre vitesse
  minimale de manœuvre : S-turns automatiques derrière et au-dessus du leader (cap décalé de
  acos(V leader / V propre), alternance à +/-1.5 NM, surveillance visuelle), puis orbite à
  3000 ft au-dessus du terrain en finale jusqu'au posé (confirmé visuellement). Suivi optique
  EO/IR + DAS du leader jusqu'à 4 NM dans toutes les directions (lock gardé hors antenne).
  Non coopératif : SEMONCE (leurres tirés devant le poste de pilotage, au poste police) — il
  obtempère une fois sur deux et suit ; sinon RENEGADE confirmé : PISTAGE (poste trail 1 NM,
  positions transmises au CDC toutes les 60 s), relève par la patrouille d'alerte à 10 min.
  Consigne d'étape adaptée sur l'horizon (semonce, pistage, temps de pistage).
- v1.93.1 : correctifs après analyse du vol 20-42 (formation sur un Flanker en fuite, A/THR coupé,
  décrochage à basse altitude). Alpha floor (incidence > 15°, train rentré, loi normale) : poussée
  maximale et aérofreins rentrés même A/THR coupé, A/THR repris à 300 KT sous AP à la sortie.
  Auto-GCAS en basse énergie (< 320 KEAS) : pleine poussée, aérofreins rentrés. Aérofreins de
  l'auto-manette rentrés si l'A/THR est coupé ; alerte « FORMATION : A/THR OFF ». Formation :
  plancher 1500 ft sol ; en mission QRA, formation sur la cible de la mission ; avertissement
  leader hostile ; leader pisté sans accrochage de tir perçu (il ne fuit plus) ; rejointe
  supersonique jusqu'à Mach 2 au-delà de 20 NM. Avion intercepté en contact radio : tient cap et
  niveau, ESCORTE VITESSE <KT>. AWACS : n'identifie plus (indicatif / type) un avion sans
  transpondeur.
- v1.94.0 : sélection d'un bandit (verrouillé et HOSTILE ou sans réponse IFF) : question sur
  l'horizon et la page LOCK « PRENDRE CAP SUR LUI ? » — INTERCEPTER (F10, clic) : l'AP prend le cap
  de collision recalculé en continu à la vitesse d'interception (au moins Mach 1.2 et 1.5 fois le
  bandit) et une altitude de sûreté (max du relief le long de la route + 2000 ft et du bandit
  + 1000 ft), fin au contact 3 NM (FORMATION POLICE / PHOTO) ; GARDER LE CAP (F12, clic, ou
  sans réponse en 20 s). Une seule question par bandit ; jamais pour un ami ou un neutre.
- v1.94.1 : formation / interception (vol 21-09 : le lock partait sur un Flanker voisin et la
  cible QRA était perdue). Lock protégé pendant une formation ou une interception : un clic sur un
  autre avion ou LOCK suivant est refusé (« LOCK GARDE SUR … — FORMATION OFF POUR CHANGER ») ;
  leader de formation et bandit intercepté pistés en continu par un faisceau dédié de l'AESA
  (+/-70°) même si le lock est ailleurs, piste extrapolée jusqu'à 30 s hors volume ; la formation
  remplace une interception en cours ; pas de question « bandit » pendant une formation.
- v1.94.2 : FORMATION OFF arrête aussi le pistage et l'interception (les rapports PISTAGE
  continuaient), touche Fin (End) pour sortir, tolérance aux fautes de frappe (FORMATIONN).
  Plus de blocage du lock pendant une formation : le lock va librement sur un bandit qui tire, la
  formation garde son leader (faisceau dédié).
- v1.95.0 : refonte de la partie air-air. HUD de production (vert monochrome, rouge hostile, jaune
  inconnu, places fixes) : bloc mode (A/A, AESA, capteurs actifs), symboles par classe, cadre de
  désignation avec identité et distance / Vc, bloc de données fixe le long de l'échelle de
  distance (identité, type ou NCTR, distance, Vc, niveau, Mach, vitesse, cap, aspect, TQ et
  capteurs, TTI, WEZ), repère de formation (réticule latéral / vertical, barre avant), question
  bandit compacte, zone A/A en bas à gauche (tâche en cours, action F10, ligne de messages A/A
  regroupés) — plus de bandeaux INFO empilés. Gestion : F10 exécute l'action suivante selon la
  situation (verrouiller la cible QRA, IFF, intercepter, formation, photo, appel, signal,
  semonce, pistage, dérouter, rapport) ; l'interception passe automatiquement en FORMATION POLICE
  au contact ; LOCK QRA. Rejointe : interception Mach 1.6-2 avec profil de décélération jusqu'au
  contact (essai : 60 NM -> en poste en 6 min 20), Mach 2 dès 10 NM en formation ; EOTS (optique
  + laser) : la cible suivie reste pistée quand le radar la perd (creux Doppler, silence).
- v1.96.0 : page LOCK supprimée (pas de TSD ni de fenêtre externe). Nouvel élément de la page
  écran « RADAR A/A » (à ajouter depuis CONFIG) : radar de tir de chasseur en B-scope (azimut
  +/-60°, distance), échos bruts RWS, pistes avec traînée d'aspect et altitude, pistes de liaison
  de données, hostiles en rouge, cible verrouillée entourée avec aspect / cap / Mach / Vc /
  distance, strobes de brouillage, faisceau de balayage, curseur d'acquisition avec couverture en
  altitude, touches de bord (RWS/TWS, LPI, RAID, AESA, JAM, IFF, PHOTO, ACM, portée) et action
  F10 ; clic sur une piste = verrouillage. Portail EOTS intégré au HUD (image optique de la cible
  verrouillée). Préréglage COMBAT (DEV) : horizon en grand, radar A/A et HSI dessous.
- v1.96.1 : élément RADAR A/A redessiné en présentation moderne Darkstar : vue en plan du secteur
  avant (+/-60°, avion à la pointe, arcs de distance, balayage animé, pistes par classe avec
  vecteur vitesse et altitude, étiquette de la cible verrouillée), vue de profil (altitude /
  distance, couverture du radar), carte de la cible (identité, type ou NCTR, capteurs en
  pastilles et TQ, distance, Vc, niveau, Mach, aspect, cap), pastilles RWS/TWS/LPI/RAID/AESA/JAM,
  portée -/+ et bouton d'action F10.
- v1.97.0 : page COMMANDES : nouvel onglet AIR-AIR (A/A) clair en six blocs — ACTION (action
  suivante F10, question bandit), CAPTEURS (A/A, RWS/TWS, émission, LPI, RAID, JAM, IFF, PHOTO),
  CIBLE (verrouiller, déverrouiller, ACM, intercepter), FORMATION (POLICE, GAUCHE, DROITE, TRAIL,
  fin, signal), POLICE DU CIEL (QRA, cible QRA, appel, dérouter, semonce, pistage, libérer,
  rapport), AUTOPROTECTION (esquive auto, leurres auto, paillettes, leurres IR) ; l'onglet
  NAVIGATION ne mélange plus l'air-air. Nouvel élément CONFIG « CMD AIR-AIR ». Préréglage COMBAT :
  horizon en haut, éléments RADAR A/A et CMD AIR-AIR en cases dessous. Instruction CMD <ONGLET>
  (CMD AA, CMD AP…) pour ouvrir un onglet de COMMANDES.
- v1.97.1 : analyse du vol 11-38 (désamorçage du scramjet à Mach 9 lors d'une interception, 13 min
  sans poussée, décrochage, abattu par un R-73). FADEC : relance automatique de la propulsion
  quand plus rien ne pousse (scramjet réamorcé si possible, sinon stato, sinon entrées ouvertes
  et turbines démarrées sous Mach 2.5, sinon consigne DESCENDRE / RALENTIR). Protection
  d'entrée d'air : incidence limitée à 6.5° sous AP (7.5° manuel), même en performances maximales
  (désamorçage à 8°). Interception et formation refusées au-delà de Mach 3 (« DESCENTE
  D'ABORD »), F10 propose la descente hypersonique. Horizon : bloc carburant compact sous le vent
  (état + bingo, ligne RTB 6 s après un changement ou en permanence au bingo) au lieu des
  bandeaux CARBURANT / RTB au centre.
- v1.98.0 : AWACS MAGIC (Link 16), en service par défaut (AWACS ON|OFF) : pistes de tous les avions
  dans 150 NM (furtifs exclus) avec déclaration HOSTILE des chasseurs adverses ; annonces MAGIC :
  PICTURE toutes les 90 s (BRA, niveau, aspect HOT / FLANC / COLD des groupes hostiles < 80 NM,
  instruction PICTURE à la demande), THREAT immédiat quand un bandit est HOT ou dans nos 6 h à
  moins de 25 NM (alarme) ; proposition d'engagement « COMMIT ? » sur le bandit le plus proche
  (< 60 NM) — F10 / COMMIT : cible assignée par Link 16 (lock même hors de portée radar, STT dès
  que notre radar l'accroche) et interception ; F12 / NO COMMIT : pas de nouvelle proposition sur
  ce bandit pendant 3 min. Bloc AWACS MAGIC dans COMMANDES > AIR-AIR.
- v1.98.1 : page COMMANDES (page complète ou case d'écran, ex. COMBAT) : molette fiable (position de
  la souris), barre de défilement élargie avec poignée glissable et clic dans la piste, boutons
  ▲ / ▼ pour passer d'un bloc au précédent / suivant (les cartes sous les boutons ne réagissent
  pas).
- v1.99.0 : AWACS MAGIC — téléaffichage sur l'horizon du bandit désigné par MAGIC (losange pointillé
  magenta + ligne BRA / niveau / aspect, flèche de direction hors champ), même sans lock de notre
  radar. COMMIT possible en hypersonique : MAGIC garde la cible en lock Link 16, l'AP lance la
  descente hypersonique (q 50 kPa, manette réduite), puis l'interception démarre automatiquement
  dès le retour sous Mach 3 (« DARKSTAR OPERATIONNEL »). Cible perdue par MAGIC ou UNLOCK : fin
  du commit.
- v1.99.1 : analyse du vol 12-10 (poste police bloqué en JONCTION 25 min, SIGNAL refusé). Cause :
  le calculateur de formation donnait à l'AP la vitesse et le cap du leader sans tenir compte du
  vent (le trafic se déplace au sol, nous dans la masse d'air) : écart statique ~50 m, jamais sous
  le seuil de 40 m du poste. Correctif : route / vitesse sol converties en cap (dérive) et vitesse
  propre, termes intégraux longitudinal / latéral près du poste (anti-emballement), mode LEADER
  LENT déclenché sur la vitesse propre nécessaire (vent arrière). SIGNAL hors poste : écart
  affiché. MAGIC : contacts à moins de 3 NM regroupés (« 1 GROUPE, 2 CONTACTS »), PICTURE annoncée
  quand l'image change (sinon toutes les 5 min, au lieu de 90 s), refus de COMMIT valable pour
  tout le groupe (plus de proposition immédiate sur l'ailier).
- v1.99.2 : analyse du vol 12-21 (« MAGIC perd tout le temps le lock », abattu par un R-77 à M2.8,
  FL830, sans poussée). Lock : quand le radar perd le STT d'une cible suivie par MAGIC (hors
  antenne, notch…), le lock repasse sur la piste Link 16 au lieu d'être perdu ; cibles verrouillées,
  gardées, désignées, interceptées ou leader de formation conservées jusqu'à 300 NM (MAGIC les suit
  jusqu'à 300 NM) — à Mach 9 elles sortaient des 95 NM et disparaissaient (« CIBLE GARDEE PERDUE »).
  Plus de seconde question « bandit » sur une cible déjà engagée par MAGIC ; une seule annonce
  THREAT par groupe. Crash : le COMMIT hypersonique coupait l'A/THR pour descendre, mais le VNAV
  reprenait la tenue d'altitude (ALT 83000) : 5 min à poussée nulle de M5 à M2.8. Correctifs :
  l'air-air (formation, évasion, interception, descente MAGIC) est prioritaire sur le VNAV, avec
  transitions propulsives de descente (scram coupé, entrées ouvertes et turbines sous M2.3) ; fin
  de commit sans interception : A/THR rétablie au palier actuel.
