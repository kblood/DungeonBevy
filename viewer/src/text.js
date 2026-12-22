// All Danish words of the page. Creature names stay as they are.
export const CLIPS = [['idle', 'Stå'], ['walk', 'Gå'], ['run', 'Løb'], ['attack_a', 'Angreb 1'], ['attack_b', 'Angreb 2'], ['special', 'Særangreb'], ['hit', 'Rammes'],
  ['death', 'Dør'], ['sleep', 'Sover'], ['eat', 'Spiser'], ['work', 'Arbejder'], ['carried', 'Bæres'], ['cheer', 'Jubler'], ['spawn', 'Dukker op']];
export const SLOT = { attack_a: 'Angreb 1', attack_b: 'Angreb 2', special: 'Særangreb' };
export const SIDE = { dungeon: 'Fangekælderen', heroes: 'Heltene' };
export const KIND = { melee: 'Nærkamp', projectile: 'Kaster eller skyder', cone: 'Kegle', area: 'Område', beam: 'Stråle', self: 'På sig selv', leap: 'Spring' };
export const DAMAGE = { physical: 'fysisk', fire: 'ild', poison: 'gift', magic: 'magi', arcane: 'magi', holy: 'lys', light: 'lys', dark: 'mørke', shadow: 'mørke', void: 'tomrum',
  frost: 'frost', ice: 'is', cold: 'kulde', acid: 'syre', soul: 'sjæl', spirit: 'sjæl', nature: 'natur', water: 'vand', sound: 'lyd', sonic: 'lyd', lightning: 'lyn', none: 'ingen' };
// word, sign, colour
export const EFFECT = {
  slow: ['Langsom', '#8fc7ff'], root: ['Fastholdt', '#b9d96b'], stun: ['Bedøvet', '#ffe07a'], blind: ['Blændet', '#d9d2ff'], poison: ['Forgiftet', '#9be35a'],
  burn: ['Brænder', '#ff9a3d'], pull: ['Trækkes', '#ffb3c7'], push: ['Skubbes', '#ffd0a0'], heal: ['Heles', '#8dffb0'], drain: ['Drænes', '#ff7fd0'],
  shield: ['Beskyttet', '#9fd8ff'], fear: ['Bange', '#c79bff'], rally: ['Opildnet', '#ffd15c'] };

// id: [side, role, looks, likes or behaviour, attack_a, attack_b, special]
export const WHO = {
  moldling: ['dungeon', 'Arbejder: graver, bærer og indtager gulv', 'Lille muldvarpevæsen med kæmpe gravekløer og en lysestump på hovedet', 'Guld', 'Klokradsen', 'Stenkast', 'Panikgravning'],
  slagmaw: ['dungeon', 'Stormer frem', 'Firbenet ovn-orne med glødende sprækker i bugen og stødtænder af jern', 'Smedjen', 'Stødtænder', 'Trampende stormløb', 'Flammeånde'],
  rotcap: ['dungeon', 'Støtte: gør fjender langsomme', 'Vandrende svamp med korte ben, bred hat og lameller', 'Spisekammeret', 'Skalle', 'Sporesky', 'Svampering'],
  gloomwing: ['dungeon', 'Spejder: blænder', 'Stor, dunkel natsværmer med fire vinger og fjeragtige følehorn', 'Studerekammeret', 'Dykspark', 'Vingestød', 'Blændende støv'],
  gravelback: ['dungeon', 'Værner: tåler meget', 'Krumrygget stengolem med mos og en krystal i brystet', 'Øvelsesgården', 'Næveslag', 'Klippekast', 'Jordskælv'],
  lanternjaw: ['dungeon', 'Styrer kampen', 'Dybhavsfisk på to tykke ben med et lysende lokkelys', 'Det oversvømmede bassin', 'Kæmpebid', 'Haleslag', 'Lokkelysets trance'],
  skitterloom: ['dungeon', 'Fældelægger', 'Ottebenet væver med tenformet krop og tråd mellem forbenene', 'Spindet', 'Dobbelt benstik', 'Spindskud', 'Trådfælde'],
  boneclerk: ['dungeon', 'Forsker og magiker', 'Tynd knogleskriver i kåbe med svævende bog og fjerpen', 'Studerekammeret', 'Pennestik', 'Blækskud', 'Papirstorm'],
  mirebelly: ['dungeon', 'Slagsbror', 'Enorm tudse med vorter og en krone af siv', 'Spisekammeret og bassinet', 'Tungepisk', 'Maveplasker', 'Sluger'],
  hexcrow: ['dungeon', 'Magiker', 'Høj troldmand med kragehoved, laset fjerkappe og kroget stav', 'Helligdommen', 'Stavhak', 'Forbandelse', 'Fjervifte'],
  ironhusk: ['dungeon', 'Elitekriger', 'Tom, hjemsøgt rustning med blå røg i stedet for hoved og et stort sværd', 'Øvelsesgården', 'Kløvende hug', 'Skulderstød', 'Rustningen sprænges'],
  candlewraith: ['dungeon', 'Dræner fjender og går gennem døre', 'Svævende voksgenfærd med dryppende kant og en flamme som hoved', 'Krypten', 'Kold berøring', 'Voksklat', 'Sjæledræn'],
  anvilhorn: ['dungeon', 'Smed og belejrer', 'Kæmpestor smed med vædderhorn, læderforklæde og krigshammer', 'Smedjen', 'Hammersving', 'Kast med glødende jern', 'Amboltens trykbølge'],
  coilmaw: ['dungeon', 'Angriber fra baghold', 'Gravende leddelt orm med en mund som kronblade', 'Jordgulv', 'Bid i spring', 'Syrespyt', 'Bryder op af jorden'],
  chestnapper: ['dungeon', 'Vogter skatkammeret', 'Levende skattekiste på små ben med tænder i låget og lang tunge', 'Skatkammeret', 'Snap', 'Tungepisk', 'Møntregn'],
  hollowregent: ['dungeon', 'Hersker: kun én i hver fangekælder', 'Tårnhøj herre med gevir, hult glødende bryst, lang kappe og svævende krone', 'Helligdommen', 'Klosving', 'Tomrumskugle', 'Fangarmenes krone'],
  boneguard: ['dungeon', 'Billig fodsoldat: rejser sig fra krypten', 'Skeletsoldat med bulet hjelm, skåret rundskjold, rustent sværd og løs kæbe', 'Krypten', 'Sværdhug', 'Kraniekast', 'Falder fra hinanden og samles igen'],
  graveknight: ['dungeon', 'Elitekriger: vækker de døde', 'Dødsridder med kranieansigt, hornet hjelm, sort rustning, stor plejl og et kistelåg som skjold', 'Krypten', 'Plejlsving', 'Slag med kistelåget', 'Vækker de døde'],
  gloop: ['dungeon', 'Deler sig og spiser rester', 'Gennemsigtig slimklump med knogler og en hjelm indeni og to øjne på toppen', 'Det oversvømmede bassin', 'Slimklask', 'Syrespyt', 'Opsluger'],
  cinderhound: ['dungeon', 'Hurtig jæger', 'Helvedeshund med tre hoveder, sort hud med glødende sprækker og brændende manke og hale', 'Smedjen', 'Tredobbelt bid', 'Overfald i spring', 'Ild fra tre gab'],
  goblin: ['dungeon', 'Billig og hurtig tyv, der kommer i flok', 'Senet og grøn med kæmpe ører og næse, lappet læder, skæv kniv og en sæk tyvekoster', 'Hulen', 'Knivstorm', 'Flaskekast', 'Bandefløjt'],
  kobold: ['dungeon', 'Bygger og reparerer fælder', 'Lille rustrød øgle med snude, hornstumper, lang hale, minelampe og et spyd lavet af en fælde', 'Værkstedet', 'Spydstik', 'Slyngeskud', 'Lægger en klapfælde'],
  levyman: ['heroes', 'Billig fodsoldat', 'Nervøs landsbymand med jernhat, spyd og træskjold', 'Flygter tidligt', 'Spydstød', 'Skjoldskub', 'Tappert råb'],
  oathguard: ['heroes', 'Værner: tåler meget', 'Ridder i fuld rustning med tårnskjold, langsværd og våbenkjortel', 'Går forrest', 'Hug', 'Skjoldslag', 'Skjoldmur'],
  stormreaver: ['heroes', 'Gør stor skade', 'Bredskuldret nordbo med bare arme, pels, fletninger og to økser', 'Slår døre ind', 'Dobbelthug', 'Spring', 'Hvirvelvind'],
  greenwarden: ['heroes', 'Skytte', 'Bueskytte med hætte, langbue, kogger og bladkappe', 'Holder sig bagest', 'Bueskud', 'Knivstik', 'Pileregn'],
  starscribe: ['heroes', 'Magiker', 'Gammel stjernemager med høj, bøjet hat, stav med kugle og langt skæg', 'Holder sig bagest', 'Stjerneskud', 'Frostring', 'Blinkspring'],
  dawnpriest: ['heroes', 'Helbreder', 'Rund og venlig præst med solkølle og røgelseskar', 'Heler de andre', 'Kølleslag', 'Solstråle', 'Helende cirkel'],
  lockfinger: ['heroes', 'Stjæler guld og afvæbner fælder', 'Maskeret tyv med to dolke og en sæk bytte', 'Går efter skatkammeret', 'Stikserie', 'Knivkast', 'Røgbombe'],
  powderbeard: ['heroes', 'Graver sig gennem mure', 'Kraftig dværg med krudttønde på ryggen, hakke og beskyttelsesbriller', 'Laver sin egen vej ind', 'Hakkesving', 'Bombekast', 'Krudttønde'],
  bellfist: ['heroes', 'Hurtig kæmper', 'Vandrende munk med bind om hænderne og en stor bronzeklokke på ryggen', 'Går efter magikere', 'Slagserie', 'Flyvende spark', 'Klokkeslag'],
  boltwright: ['heroes', 'Belejrer', 'Gnomagtig ingeniør på en lille tobenet gangmaskine', 'Ødelægger fælder', 'Tung armbrøst', 'Maskintramp', 'Netskud'],
  horncaller: ['heroes', 'Styrker de andre', 'Bannerbærer i rustning med stort krumt horn og flag på ryggen', 'Holder sig i midten', 'Bannerstød', 'Hornstød', 'Samlende banner'],
  lionmarshal: ['heroes', 'Invasionens hersker', 'Hærfører i gylden rustning med løvemanke, kappe og stort tohåndssværd', 'Kommer i sidste bølge', 'Bredt sving', 'Lysbølge', 'Sværdet fra himlen'] };
export const ORDER = Object.keys(WHO);
