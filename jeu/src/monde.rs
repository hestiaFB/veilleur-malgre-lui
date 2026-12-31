//! La simulation : le héros, les objets et le metteur en scène. Aucun dessin ici.
use crate::air::{self, Air, Ambiance};
use crate::sauvegarde::Sauvegarde;
use crate::scenes::*;
use crate::temps::{Meteo, Temps};
use std::collections::{BTreeMap, VecDeque};
use std::rc::Rc;

pub const PHARE_X: f32 = 304.0;
pub const GALERIE_Y: f32 = 92.0;
/// Le perchoir de la mouette, en haut de l'ardoise.
pub const PERCHOIR: (f32, f32) = (271.0, 167.0);
/// Ce qui reste sur l'île d'une saynète à l'autre, jusqu'au fondu.
pub const RESTENT: [Objet; 4] = [Objet::Bonhomme, Objet::Pierre, Objet::Renne, Objet::Chateau];
pub const FEU_X: f32 = 196.0;
pub const TENTE_X: f32 = 164.0;
/// Il traîne les pieds quand tout va bien, et accélère quand il est énervé.
const VITESSE: f32 = 36.0;

/// Hauteur du sol du rocher.
pub fn sol(x: f32) -> f32 {
    let bord = ((132.0 - x).max(0.0) * 0.45) + ((x - 348.0).max(0.0) * 0.45);
    (204.0 + bord + (x * 0.09).sin() * 0.9).round()
}

/// De combien le fond descend, au bout de l'île à gauche.
pub fn creux(x: f32) -> f32 { (120.0 - x).max(0.0) * 0.8 }

#[derive(Clone)]
pub struct Rng(u32);
impl Rng {
    pub fn new(g: u32) -> Self { Rng(g | 1) }
    pub fn n(&mut self, max: u32) -> u32 {
        self.0 ^= self.0 << 13; self.0 ^= self.0 >> 17; self.0 ^= self.0 << 5;
        self.0 % max.max(1)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Acteur {
    pub x: f32, pub y: f32, pub tx: f32, pub ty: f32, pub v: f32,
    pub sous: Option<Objet>,
    pub gauche: bool,
    pub age: f32,
}
impl Acteur {
    fn en(x: f32, y: f32) -> Self { Acteur { x, y, tx: x, ty: y, v: 0.0, sous: None, gauche: false, age: 0.0 } }
    pub fn arrive(&self) -> bool { self.x == self.tx && self.y == self.ty }
}

fn lisser(k: f32) -> f32 { let k = k.clamp(0.0, 1.0); k * k * (3.0 - 2.0 * k) }

fn vers(x: &mut f32, y: &mut f32, tx: f32, ty: f32, pas: f32) -> bool {
    let (dx, dy) = (tx - *x, ty - *y);
    let d = dx.hypot(dy);
    if d <= pas { *x = tx; *y = ty; true } else { *x += dx / d * pas; *y += dy / d * pas; false }
}

fn lieu(l: Lieu) -> (f32, bool) {
    match l {
            Lieu::Quai => (125.0, false),
            Lieu::Etabli => (crate::vie::ETABLI_X + 17.0, false),
            Lieu::Tente => (TENTE_X, false),
            Lieu::Toile => (TENTE_X + 16.0, false),
            Lieu::Feu => (FEU_X + 15.0, false),
            Lieu::Milieu => (244.0, false),
            Lieu::Ardoise => (254.0, false),
            Lieu::Maison => (340.0, false),
            Lieu::Pied => (PHARE_X - 21.0, false),
            Lieu::Porte => (PHARE_X, false),
            Lieu::Cable => (PHARE_X + 11.0, false),
            Lieu::Pointe => (347.0, false),
            Lieu::Galerie => (PHARE_X - 12.0, true),
            Lieu::Seau => (crate::seau::CHEZ_LUI, false),
    }
}

#[derive(Clone)]
pub struct Heros { pub x: f32, pub y: f32, pub gauche: bool, pub pose: Pose, pub haut: bool, escalier: f32, pub suit: Option<(Objet, f32, f32)>,
    /// Chemin parcouru à pied : c'est lui qui anime les jambes, pour qu'elles ne patinent pas.
    pub chemin: f32,
    /// La pose précédente, pour passer en douceur de l'une à l'autre.
    pub avant: Pose }

/// L'état du phare. Tout ce qui est rafistolé reste visible jusqu'au fondu.
#[derive(Clone, Copy, Debug)]
pub struct Phare {
    pub panne: Option<Panne>,
    pub salete: Salete,
    /// Secondes depuis la dernière panne, et depuis la dernière réparation.
    pub depuis: f32, pub repare: f32,
    /// Éteint à l'interrupteur.
    pub eteint: bool,
    /// Inclinaison en radians, qui rejoint doucement `vise`.
    pub angle: f32, vise: f32,
    /// 0 = le vrai toit, 1 casserole, 2 parapluie, 3 barque, 4 seau.
    pub toit: u8,
    /// Le toit qu'on lui a pris.
    pub toit_perdu: u8,
    /// Couleur de l'ampoule de rechange : 0 normale, 1 rose, 2 verte.
    pub teinte: u8,
    /// 0 rien, 1 planches, 2 tableau accroché sur le trou.
    pub trou: u8,
    pub scotch: bool, pub etai: bool, pub pansement: bool,
    /// Remonté à la va-vite, dans le désordre.
    pub refait: bool,
    pub retourne: bool,
    /// Il suit la main géante.
    pub emporte: bool,
    /// Pannes depuis le début de la scénette, notées à la craie sur l'ardoise.
    pub compte: u8,
    /// Son inclinaison au moment où il a basculé.
    pub depart: f32,
    /// Les coups de tampon reçus.
    pub croix: u8,
    /// Son toit a roulé plus loin.
    pub decoiffe: bool,
}
impl Phare {
    /// La soupe de la casserole s'en va avec elle : la lumière redevient claire.
    fn essuyer(&mut self) { if self.teinte == 3 { self.teinte = 0; } }
    fn neuf() -> Self { Phare { panne: None, salete: Salete::Fiente, depuis: 9.0, repare: 9.0, eteint: false, angle: 0.0, vise: 0.0, toit: 0, toit_perdu: 0, teinte: 0, trou: 0, scotch: false, etai: false, pansement: false, refait: false, retourne: false, emporte: false, compte: 0, depart: 0.0, croix: 0, decoiffe: false } }
}

/// Un morceau de scénette, choisi au moment où il commence.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Morceau { Scene(usize), Calme(f32), Panne, Chute, Fin,
    /// Une scène choisie d'avance, qui attend son tour comme une panne.
    Choisie(usize) }

/// Le rideau de cinéma entre deux sketchs.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Rideau { Ouvre, Ouvert, Ferme, Noir }
const FERME: f32 = 2.4;
const NOIR: f32 = 0.55;
const OUVRE: f32 = 1.1;

#[derive(Clone)]
pub struct Monde {
    /// Horloge des animations. Remise à zéro derrière chaque fondu : au bout de quelques heures, un f32 n'est plus assez fin et tout saccade.
    pub t: f32,
    /// Dérive des nuages, en secondes. En f64, et jamais liée à l'heure : ils glissent sans à-coup.
    pub derive: f64,
    /// Le plafond de nuages affiché, de 0 à 1 : il suit celui du temps qu'il fait, sans à-coup.
    pub plafond: f32,
    /// Le petit voilier, lui, garde son cap quel que soit le vent.
    pub cap: f64,
    /// L'air qu'on voit : il rejoint en douceur le temps qu'il fait.
    pub air: Air,
    /// Neige au sol, de 0 à 1. Elle s'épaissit tant qu'il neige, puis fond lentement.
    pub blanc: f32,
    /// Chemins parcourus par le vent et par la houle : ils avancent plus ou moins vite, sans jamais sauter.
    pub souffle: f32, pub houle: f32,
    /// Le dernier éclair : son âge en secondes, et sa forme.
    pub eclair: (f32, i32), prochain_eclair: f32,
    /// La vraie météo, quand une carte Home Assistant l'envoie.
    pub ambiance: Option<Ambiance>,
    pub temps: Temps,
    /// Le temps qu'il fait, tiré au sort à chaque sketch, sauf si --meteo l'impose.
    pub meteo: Meteo,
    pub heros: Heros,
    pub objets: BTreeMap<Objet, Acteur>,
    pub bulle: Option<(Option<Objet>, Icone)>,
    /// Combien de fois chaque idée a été dite : la bulle suivante la dira autrement.
    dits: [u8; 32],
    pub enleves: Vec<Decor>,
    pub ploufs: Vec<(f32, f32, f32)>,
    /// Depuis combien de temps le héros a cette attitude.
    pub depuis: f32,
    attitude_prec: Pose,
    dernier_rale: usize,
    /// Secondes de calme qui restent avant le prochain ennui. Il tombe à zéro n'importe quand.
    reste: f32,
    /// Le vide entre deux événements : combien de temps il dure, et quand il tourne la tête. `patient` : le prochain ennui attendra ce vide, au lieu de couper son geste.
    vide: (f32, f32), patient: bool,
    /// L'occupation que le dernier ennui a coupée : il la reprend souvent après.
    coupee: Option<(usize, Vec<Etape>)>,
    /// Ce qu'il porte dans les bras.
    pub charge: Option<Charge>,
    pub seau: crate::seau::Seau,
    /// Les poissons qui sèchent sous la toile, avec le temps passé depuis le dernier. Ceux de la poêle.
    pub seches: (u8, f32), pub friture: u8,
    /// Ses prises, pendant qu'on déroule une partie de pêche.
    prises: u32,
    /// Depuis quand la lavande est arrosée, et écrasée.
    pub fleurie: Option<f32>, pub aplatie: Option<f32>,
    /// La mouette est sur sa tête.
    perchee: bool,
    /// La mouette porte l'écharpe qu'il lui a tricotée.
    pub echarpe: bool,
    /// Il a plu il y a peu : 1 pendant l'averse, puis cela sèche en vingt minutes.
    mouille: f32,
    /// Le jour de l'année qu'apporte une saynète de fête choisie au menu.
    pub date_forcee: Option<(u32, u32)>,
    /// Où en est la radio, tiré au sort à chaque lever de rideau : ce n'est pas un feuilleton. `bricole` : il y a déjà touché dans cette scénette.
    pub radio: u8, bricole: bool,
    /// La moustache coupée de travers.
    pub rase: bool,
    /// Tiré à chaque lever de rideau : ce qui passera au loin.
    pub alea: i32,
    /// De combien d'heures l'horloge s'est trompée, et où elle va. Zéro, sauf au changement d'heure.
    decalage: (f32, f32),
    /// À quelle vitesse le soir tombe, en heures par seconde.
    crepuscule: f32,
    /// Heure imposée le temps d'une saynète de nuit choisie au menu en plein jour.
    pub heure_forcee: Option<f32>,
    /// Le temps qu'apporte une saynète choisie au menu, et la neige au sol qu'il y avait avant.
    temps_force: Option<(Air, f32)>,
    /// Le vrai jour et la vraie heure, quand une saynète choisie au menu en change.
    vrai: Option<Temps>,
    /// Ce qu'il a dégagé à la pelle, d'un x à l'autre, et à quel point (1 = le sol est nu).
    /// Le gardien aussi a été tamponné.
    pub refuse: bool,
    /// La neige du toit du phare est déjà tombée.
    pub toit_nu: bool,
    pub degage: Option<(f32, f32, f32)>, recouvre: bool,
    pub effets: Vec<(Effet, f32, f32)>,
    /// Ce qui a déjà fait rire dans cette histoire. L'événement imposé, pour les essais.
    sortes: Vec<Sorte>, sec: bool, pub greffe: Option<usize>,
    /// L'événement choisi dans le menu pour la prochaine carte : (carte, 0 sans événement, 1 pour le premier).
    impose: Option<(usize, usize)>,
    /// L'événement de la carte en cours : 0 sans événement, 1 pour le premier.
    variante: usize,
    /// Le dernier appui reçu, et combien depuis le début. Pour savoir ce qui a fait réagir l'île.
    pub appuis: (u32, &'static str),
    /// Ce qu'il porte, et la mouette : avec depuis quand.
    pub habits: Vec<(Habit, f32)>,
    /// Ce qui est noté sur l'ardoise. Les bûches du tas.
    pub note: crate::ardoise::Note, pub bois: u8,
    /// La vue : où elle est, et où elle va (x, y, grossissement).
    /// Combien de fois de suite on l'a touché, et depuis quand.
    insiste: (u8, f32),
    /// Les traces visibles dans cette scénette, et où en est le nid (0 : pas de nid). Rien ne change sous nos yeux.
    pub traces: Vec<Trace>, pub couvee: u8,
    /// Les étiquettes de l'huissier encore collées, celle qu'il arrache dans cette scénette, et si la mouette en porte une.
    pub etiquettes: u8, pub arrache: u8, pub affublee: bool,
    /// Ce qu'on vient de toucher du doigt : quoi, depuis quand, et où.
    pub touche: Option<(Touche, f32, f32, f32)>,
    pub sauvegarde: Sauvegarde,
    pub phare: Phare,
    programme: VecDeque<Morceau>,
    /// Ce qui a déjà cassé dans cette scénette.
    casses: Vec<Panne>,
    rideau: Rideau,
    rideau_t: f32,
    /// Vrai : l'iris se referme sur le héros. Faux : simple fondu au noir.
    pub iris: bool,
    /// Faux pendant les tests et les captures : rien n'est écrit sur le disque.
    pub persistant: bool,
    /// Partagées : une copie du monde (voir bande.rs) ne recopie pas les scènes.
    scenes: Rc<Vec<Scene>>,
    courante: Option<usize>,
    etapes: Vec<Etape>,
    etape: usize,
    chrono: f32,
    recentes: Vec<usize>,
    rng: Rng,
}

/// Entre deux événements, rien : de une à dix secondes, tirées au hasard.
const VIDE: (f32, f32) = (1.0, 10.0);
/// Une bulle reste au moins le temps d'être lue.
fn duree_bulle(s: f32) -> f32 { s.max(1.3) }

/// Une ligne du menu. `temps` : un élément par événement, avec le temps qu'il demande.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
pub struct Choix { pub nom: String, pub titre: String, pub rayon: Rayon, pub numero: u16, pub temps: Vec<Option<Ciel>> }

impl Monde {
    pub fn new(scenes: Vec<Scene>, sauvegarde: Sauvegarde, temps: Temps, ambiance: Option<Ambiance>, graine: u32) -> Self {
        let mut m = Monde {
            t: 0.0, derive: 0.0, plafond: 0.0, cap: 0.0, air: Air::default(), blanc: 0.0, souffle: 0.0, houle: 0.0, eclair: (9.0, 0), prochain_eclair: 4.0, ambiance, meteo: temps.meteo, temps,
            heros: Heros { x: FEU_X + 14.0, y: sol(FEU_X + 14.0), gauche: false, pose: Pose::Debout, haut: false, escalier: 0.0, suit: None, chemin: 0.0, avant: Pose::Debout },
            objets: BTreeMap::new(), bulle: None, dits: std::array::from_fn(|i| (crate::pinceau::hasard(graine as i32 % 9000 + i as i32 * 37) * 200.0) as u8), enleves: vec![], ploufs: vec![], depuis: 0.0, attitude_prec: Pose::Debout, dernier_rale: 9, vide: (0.0, 0.0), patient: false, reste: 0.0, coupee: None, charge: None, seau: crate::seau::Seau::neuf(), seches: (0, 9.0), friture: 1, prises: 0, fleurie: None, aplatie: None, perchee: false, echarpe: false, mouille: 0.0, date_forcee: None, radio: 0, bricole: false, rase: false, alea: 0, crepuscule: 9.0, decalage: (0.0, 0.0), vrai: None, heure_forcee: None, temps_force: None, refuse: false, toit_nu: false, degage: None, recouvre: false, effets: vec![], sauvegarde, phare: Phare::neuf(),
            traces: vec![], couvee: 0, etiquettes: 0, arrache: 0, affublee: false, touche: None,
            sortes: vec![], sec: false, greffe: None, impose: None, variante: 0, appuis: (0, ""), habits: vec![], note: crate::ardoise::Note::vierge(graine % 1_000_000), bois: 4, insiste: (0, 9.0),
            programme: VecDeque::new(), casses: vec![], rideau: Rideau::Ouvre, rideau_t: 0.0, iris: true,
            persistant: false,
            scenes: Rc::new(scenes), courante: None, etapes: vec![], etape: 0, chrono: 0.0, recentes: vec![],
            rng: Rng::new(graine),
        };
        m.changer_d_air();
        m.blanc = if m.air.neige > 0.0 { m.tapis() } else { 0.0 };
        m.lever_de_rideau(None);
        m
    }

    /// Le phare fait son travail.
    pub fn eclaire(&self) -> bool { self.phare.panne.is_none() && !self.phare.eteint }
    /// Le rideau : 1 = grand ouvert, 0 = noir.
    pub fn rideau(&self) -> f32 {
        let t = self.rideau_t;
        match self.rideau {
            Rideau::Ouvert => 1.0,
            Rideau::Noir => 0.0,
            Rideau::Ouvre => (t / OUVRE).min(1.0),
            // L'iris marque un temps d'arrêt sur sa tête, puis se ferme.
            Rideau::Ferme if self.iris => if t < 0.9 { 1.0 - 0.82 * lisser(t / 0.9) } else if t < 1.9 { 0.18 } else { 0.18 * (1.0 - lisser((t - 1.9) / 0.5)) },
            Rideau::Ferme => 1.0 - lisser(t / (FERME - 0.9)),
        }
    }
    /// À quel point il est énervé, de 0 à 1. Ça monte à chaque panne, et ça retombe quand le phare remarche.
    pub fn enerve(&self) -> f32 { if self.phare.panne.is_some() { (0.4 + 0.12 * self.phare.compte as f32).min(1.0) } else { 0.0 } }
    /// La mouette rit quand il lui arrive malheur.
    /// Depuis quand il a cette attitude : zéro à l'image même où il la prend.
    pub fn age_de_la_pose(&self) -> f32 { if self.attitude() == self.attitude_prec { self.depuis } else { 0.0 } }
    pub fn moquerie(&self) -> bool { matches!(self.attitude(), Pose::Plante | Pose::Sonne | Pose::Poing | Pose::Colere | Pose::Trepigne | Pose::JetteCap | Pose::Facepalm | Pose::Carbonise | Pose::Electrise | Pose::Trempe) }
    /// Ce que le héros exprime vraiment : quand il est debout sans rien faire, la bulle prend le dessus.
    pub fn attitude(&self) -> Pose {
        if self.heros.pose != Pose::Debout { return self.heros.pose; }
        match self.bulle {
            Some((None, Icone::Colere)) => Pose::Colere,
            Some((None, Icone::Exclamation)) => Pose::Surprise,
            Some((None, Icone::Question)) => Pose::Doute,
            Some((None, Icone::Points)) => Pose::Croise,
            _ => Pose::Debout,
        }
    }
    /// Depuis quand il tient cette attitude, et laquelle il quitte.
    fn suivre_attitude(&mut self, dt: f32) {
        let p = self.attitude();
        if p != self.attitude_prec { self.heros.avant = self.attitude_prec; self.attitude_prec = p; self.depuis = 0.0; } else { self.depuis += dt; }
    }
    /// Le temps à rejoindre : celui de la scénette, le vrai si on le connaît, ou la tempête d'une carte.
    fn air_voulu(&self) -> Air {
        let a = self.temps_force.map(|f| f.0).unwrap_or_else(|| self.ambiance.map_or_else(|| Air::de(self.meteo), |a| a.air));
        if self.effet(Effet::Tempete).is_some() { return Air { orage: a.orage, neige: a.neige, gel: a.gel, ..air::TEMPETE }; }
        if self.effet(Effet::Eclaircie).is_some() { return Air { pluie: 0.0, grele: 0.0, orage: 0.0, ..a }; }
        a
    }
    /// Une nouvelle météo arrive de Home Assistant. Elle s'installe en douceur ; la durée compte dès la scénette suivante.
    pub fn recevoir(&mut self, a: Ambiance) { self.meteo = a.air.meteo(); self.ambiance = Some(a); }
    /// Un flocon, même à Noël sans vraie météo.
    /// L'heure vient d'être relue : l'horloge de l'île se trompe toujours d'autant.
    pub fn redecaler(&mut self) { self.temps.heure = (self.temps.heure + self.decalage.0).rem_euclid(24.0); }
    pub fn decale(&self) -> bool { self.decalage.0 != self.decalage.1 }
    fn noel_blanc(&self) -> bool { self.ambiance.is_none() && self.temps.neige() }
    /// Ce que la neige qui tombe peut poser au sol, de 0 à 1.
    fn tapis(&self) -> f32 { (self.air.neige / 0.4).min(1.0) }
    pub fn flocons(&self) -> f32 { if self.noel_blanc() { 1.0 } else { self.air.neige } }
    pub fn neige_au_sol(&self) -> f32 { if self.noel_blanc() { 1.0 } else { self.blanc } }
    pub fn gouttes(&self) -> f32 { if self.noel_blanc() { 0.0 } else { self.air.pluie } }
    pub fn gris(&self) -> f32 { self.air.gris() }
    /// Le temps qu'aime une carte.
    fn fait(&self, c: Ciel) -> bool {
        if c == Ciel::NeigeAuSol { return self.neige_au_sol() > 0.6; }
        let Some(a) = &self.ambiance else { return false };
        match c { Ciel::Orage => a.air.orage > 0.3, Ciel::Vent => a.air.vent > 0.5, Ciel::Neige => a.air.neige > 0.1, Ciel::Brume => a.air.brume > 0.6,
            Ciel::PluieEtVent => a.air.pluie > 0.2 && a.air.vent > 0.35, Ciel::Chaud => a.air.chaleur > 0.5, Ciel::NeigeAuSol => unreachable!(),
            Ciel::Pluie => a.air.pluie > 0.2, Ciel::Grele => a.air.grele > 0.3, Ciel::Gel => a.air.gel > 0.5,
            Ciel::Beau => a.air.gris() < 0.1 && a.air.nuages < 0.35 && a.air.chaleur < 0.5, Ciel::Couvert => a.air.nuages > 0.6 && a.air.pluie + a.air.neige + a.air.grele + a.air.brume + a.air.orage < 0.05,
            Ciel::Eclaircie => self.mouille > 0.2 && a.air.nuages < 0.75 && a.air.pluie + a.air.neige + a.air.grele + a.air.brume + a.air.orage < 0.05 }
    }
    fn poids(&self, i: usize) -> u32 { let s = &self.scenes[i]; s.poids * if s.aime.is_some_and(|c| self.fait(c)) { 4 } else { 1 } }
    /// Depuis combien de temps la bulle est affichée.
    /// La mouette se sert dans le seau : depuis combien de temps.
    pub fn vol_au_seau(&self) -> Option<f32> { matches!(self.etapes.get(self.etape), Some(Etape::Avaler)).then_some(self.chrono) }
    pub fn age_bulle(&self) -> f32 { self.chrono }
    /// Et pour combien de temps encore.
    pub fn reste_bulle(&self) -> f32 { match self.etapes.get(self.etape) { Some(Etape::Penser(_, s) | Etape::Parler(_, _, s)) => duree_bulle(*s) - self.chrono, _ => 1.0 } }
    /// La combien-tième fois on dit cela. Le départ change à chaque lancement.
    pub fn dits(&self, i: Icone) -> usize { self.dits[i as usize] as usize }
    fn dire(&mut self, qui: Option<Objet>, i: Icone, debut: bool) { if debut { let k = &mut self.dits[i as usize]; *k = k.wrapping_add(1); } self.bulle = Some((qui, i)); }
    pub fn effet(&self, e: Effet) -> Option<f32> { self.effets.iter().find(|f| f.0 == e).map(|f| f.1) }
    /// L'inclinaison du phare, avec tout ce qui le pousse ou le tire.
    pub fn penchant(&self) -> f32 {
        if self.gag(Gag::Penche).is_some() { return crate::gags::penche(self); }
        let p = &self.phare;
        if p.panne.is_some_and(|c| c.tombe()) { return 0.0; }
        let vacille = self.effet(Effet::Vacille).map_or(0.0, |t| if t < 0.95 { 0.075 * (t / 0.95 * 3.1416).sin() } else { 0.24 * lisser((t - 0.95) / 1.3) });
        let corde = self.barque().map_or(0.0, |x| -0.3 * lisser((96.0 - x) / 17.0));
        let chat = -crate::immenses::poussee(self);
        p.angle + vacille + corde + chat + 0.04 * p.croix as f32 + crate::degats::penche(self)
    }
    /// La barque attachée au phare, avec ou sans lui dedans.
    pub fn barque(&self) -> Option<f32> {
        self.effet(Effet::Corde)?;
        if self.heros.pose == Pose::Rame { Some(self.heros.x) } else { self.objets.get(&Objet::Barque).map(|b| b.x) }
    }
    /// Le phare qui marche : son décalage (x, y), son inclinaison, et le nombre de pas faits.
    pub fn promenade(&self) -> Option<(f32, f32, f32, f32)> {
        let t = self.effet(Effet::Depart)?;
        let debout = lisser((t - 1.0) / 0.7);
        let s = (t - 2.4).max(0.0);
        let (dx, pas) = (-60.0 * s, s / 0.45);
        // Au bout de l'île, il continue au fond de l'eau.
        let creux = creux(PHARE_X + dx);
        let w = (pas * 3.1416).sin();
        let tremble = if t < 1.7 { (self.t * 47.0).sin() * 0.02 * (t / 1.0).min(1.0) } else { 0.0 };
        Some((dx, -21.0 * debout - w.abs() * 2.4 + creux, tremble + if s > 0.0 { -0.05 * lisser(s) + w * 0.035 } else { -0.07 * lisser((t - 1.8) / 0.3) }, pas))
    }
    pub fn pluie(&self) -> bool { self.effet(Effet::Eclaircie).is_none() && self.meteo == Meteo::Pluie || self.effet(Effet::Tempete).is_some() }
    pub fn scene(&self) -> Option<&Scene> { self.courante.map(|i| &self.scenes[i]) }

    /// Remet tout en place entre deux saynètes.
    fn ranger(&mut self) {
        // La mouette reste, et rentre sur son tableau. Le bonhomme de neige et la pierre aussi, jusqu'au fondu.
        self.objets.retain(|o, _| *o == Objet::Goeland || RESTENT.contains(o));
        {
            let g = self.objets.entry(Objet::Goeland).or_insert(Acteur::en(PERCHOIR.0, PERCHOIR.1));
            g.sous = None; (g.tx, g.ty) = PERCHOIR; g.v = 85.0;
        }
        self.bulle = None;
        // L'horloge se remet à l'heure juste.
        self.temps.heure = (self.temps.heure - self.decalage.0).rem_euclid(24.0); (self.decalage, self.crepuscule) = ((0.0, 0.0), 9.0);
        if self.charge == Some(Charge::Seau) { self.poser_le_seau(); }
        (self.charge, self.perchee) = (None, false);
        self.effets.retain(|e| matches!(e.0, Effet::Gag(g) if g.reste()));
        self.habits.retain(|h| !h.0.passe());
        self.enleves.clear();
        let h = &mut self.heros;
        h.escalier = 0.0;
        h.suit = None;
        h.pose = Pose::Debout;
        if !h.haut {
            h.x = h.x.clamp(124.0, 350.0);
            h.y = sol(h.x);
        }
    }

    fn possible(&self, s: &Scene) -> bool {
        (s.moments.is_empty() || s.moments.contains(&self.temps.moment()))
            && s.fete.map_or(true, |f| self.temps.est(f)) && s.saison.map_or(true, |x| x == self.temps.saison())
            && s.jour.map_or(true, |j| self.temps.md() == j)
            && s.pluie.map_or(true, |p| p == self.pluie() || !p && self.sous_la_pluie(s))
            && s.seulement.map_or(true, |c| self.fait(c))
            && !(s.doux && (self.fait(Ciel::Gel) || self.fait(Ciel::Neige) || self.neige_au_sol() > 0.2))
            && s.radio.map_or(true, |n| n == self.radio && (!self.bricole || s.role == Role::Chute))
            && ![Objet::Bonhomme, Objet::Renne, Objet::Chateau].iter().any(|o| self.objets.contains_key(o) && s.etapes.iter().any(|e| matches!(e, Etape::Montrer(p, ..) if p == o)))
            && s.humeur.map_or(true, |h| if h > 0 { self.sauvegarde.humeur >= 3 } else { self.sauvegarde.humeur <= -3 })
            && !(s.prudente && self.ambiance.is_some_and(|a| a.prudence))
    }

    /// Une scène de temps sec a parfois sa version mouillée.
    fn sous_la_pluie(&self, s: &Scene) -> bool { s.greffes().iter().any(|g| matches!(g.si, Some(Ciel::Pluie | Ciel::PluieEtVent)) && self.observe(g.si.unwrap())) }
    /// Le temps d'un événement : vraiment là, et sans danger.
    fn observe(&self, c: Ciel) -> bool { !self.ambiance.is_some_and(|a| a.prudence) && if c == Ciel::Pluie { self.pluie() && self.gouttes() > 0.05 } else { self.fait(c) } }
    pub fn gag(&self, g: Gag) -> Option<f32> { self.effet(Effet::Gag(g)) }
    pub fn porte(&self, h: Habit) -> Option<f32> { self.habits.iter().find(|x| x.0 == h).map(|x| x.1) }
    /// L'événement qui se greffe, ou rien. Le temps du jour passe d'abord, et rien ne fait rire deux fois de la même façon.
    fn greffer(&mut self, v: &[Greffe], sec: bool) -> Option<usize> {
        if let Some((_, n)) = self.impose { return n.checked_sub(1).filter(|n| *n < v.len()); }
        if let Some(n) = self.greffe { return (!v.is_empty()).then(|| n % v.len()); }
        let libre = |g: &Greffe| g.sorte.map_or(true, |s| !self.sortes.contains(&s));
        let temps: Vec<usize> = (0..v.len()).filter(|&i| v[i].si.is_some_and(|c| self.observe(c) && (!sec || matches!(c, Ciel::Pluie | Ciel::PluieEtVent))) && (sec || libre(&v[i]))).collect();
        let autres: Vec<usize> = (0..v.len()).filter(|&i| v[i].si.is_none() && libre(&v[i])).collect();
        let choix = if !temps.is_empty() && (sec || self.rng.n(10) < 6) { temps } else if !autres.is_empty() && !sec && self.rng.n(10) < if self.court() && self.calme() { 1 } else { 4 } { autres } else { return None };
        Some(choix[self.rng.n(choix.len() as u32) as usize])
    }

    /// Pioche sans remise : une carte ne revient que lorsque toutes celles possibles sont sorties.
    fn piocher(&mut self, garder: impl Fn(&Scene) -> bool) -> Option<usize> {
        let tous: Vec<usize> = (0..self.scenes.len()).filter(|&i| { let s = &self.scenes[i]; s.poids > 0 && s.histoire.is_none() && s.etiquettes.is_none() && garder(s) && !(self.court() && s.traine()) && self.possible(s) }).collect();
        // Jamais deux fois le même effet dans une histoire, tant qu'il reste autre chose.
        let neufs: Vec<usize> = tous.iter().copied().filter(|&i| !self.scenes[i].sorte.iter().any(|x| self.sortes.contains(x))).collect();
        let tous = if neufs.is_empty() { tous } else { neufs };
        if tous.is_empty() { return None; }
        let mut choix: Vec<usize> = tous.iter().copied().filter(|&i| !self.sauvegarde.vus.contains(&self.scenes[i].nom)).collect();
        if choix.is_empty() {
            // Pioche épuisée : on remélange.
            let noms: Vec<String> = tous.iter().map(|&i| self.scenes[i].nom.clone()).collect();
            self.sauvegarde.vus.retain(|v| !noms.contains(v));
            choix = tous;
        }
        // On écarte les dernières cartes jouées, tant qu'il en reste d'autres.
        for n in (0..=self.recentes.len()).rev() {
            let frais = &self.recentes[self.recentes.len() - n..];
            let autres: Vec<usize> = choix.iter().copied().filter(|i| !frais.contains(i)).collect();
            if !autres.is_empty() { choix = autres; break; }
        }
        let total: u32 = choix.iter().map(|&i| self.poids(i)).sum();
        if total == 0 { return None; }
        let mut n = self.rng.n(total);
        let i = choix.into_iter().find(|&i| { let p = self.poids(i); if n < p { true } else { n -= p; false } })?;
        self.sauvegarde.vus.push(self.scenes[i].nom.clone());
        self.enregistrer();
        Some(i)
    }

    /// La suite de la scénette, ou rien si elle est finie. Une panne est toujours réparée avant de continuer.
    fn choisir(&mut self) -> Option<usize> {
        // La réparation choisie au menu passe avant le tirage.
        if let (Some(p), Some(Morceau::Scene(i))) = (self.phare.panne, self.programme.front()) { if self.scenes[*i].repare == Some(p) { let i = *i; self.programme.pop_front(); return Some(i); } }
        if let Some(p) = self.phare.panne { if let Some(i) = self.piocher(|s| s.repare == Some(p)) { return Some(i); } }
        if self.reste > 4.0 && !matches!(self.programme.front(), Some(Morceau::Scene(_))) { return self.occupation(); }
        while let Some(m) = self.programme.pop_front() {
            let i = match m {
                Morceau::Scene(i) | Morceau::Choisie(i) => Some(i),
                Morceau::Fin => self.piocher(|s| s.role == Role::Fin).or_else(|| self.piocher(|s| s.role == Role::Chute && !s.rare)),
                Morceau::Calme(s) => { self.reste = s; self.occupation() }
                Morceau::Panne => {
                    // On évite de casser deux fois la même chose dans une scénette.
                    let deja = self.casses.clone();
                    self.piocher(|s| s.role == Role::Panne && !s.rare && s.casse().map_or(true, |c| !deja.contains(&c))).or_else(|| self.piocher(|s| s.role == Role::Panne && !s.rare))
                }
                Morceau::Chute => self.piocher(|s| s.role == Role::Chute && !s.rare),
            };
            if i.is_some() { return i; }
        }
        None
    }

    /// Remet tout à zéro et compose une nouvelle scénette, au hasard ou autour d'une carte.
    fn lever_de_rideau(&mut self, autour: Option<usize>) {
        self.t = 0.0;
        self.se_souvenir();
        self.alea = self.rng.n(9000) as i32;
        (self.radio, self.bricole, self.rase) = (self.rng.n(5) as u8, false, false);
        self.objets.clear();
        self.ranger();
        (self.seau, self.fleurie, self.aplatie) = (crate::seau::Seau::neuf(), None, None);
        (self.seches, self.friture) = ((0, 9.0), 1);
        self.ploufs.clear();
        self.phare = Phare::neuf();
        self.casses.clear(); self.sortes.clear(); self.habits.clear(); self.effets.clear();
        (self.note, self.bois) = (crate::ardoise::Note::vierge((self.derive * 10.0) as u32), 3 + self.rng.n(3) as u8);
        (self.heure_forcee, self.date_forcee) = (None, None);
        if let Some(v) = self.vrai.take() { self.temps = v; }
        (self.degage, self.recouvre, self.toit_nu, self.refuse) = (None, false, false, false);
        if let Some((_, blanc)) = self.temps_force.take() { self.blanc = blanc; self.changer_d_air(); }
        (self.heros.x, self.heros.haut) = (FEU_X + 14.0, false);
        self.heros.y = sol(self.heros.x);
        self.courante = None;
        self.chrono = 0.0;
        self.rideau = Rideau::Ouvre;
        self.rideau_t = 0.0;
        self.meteo = if let Some(a) = &self.ambiance { a.air.meteo() } else if self.temps.meteo_fixe { self.temps.meteo } else { match self.rng.n(10) { 0..=4 => Meteo::Clair, 5..=7 => Meteo::Nuages, _ => Meteo::Pluie } };
        // Derrière le rideau, le temps tiré au sort s'installe d'un coup. Le vrai, lui, continue sa vie.
        if self.ambiance.is_none() { self.changer_d_air(); }
        (self.souffle, self.houle, self.eclair.0) = (0.0, 0.0, 9.0);
        self.derive += 137.0;
        self.iris = self.rng.n(4) > 0;
        (self.reste, self.coupee, self.echarpe) = (0.0, None, false);
        (self.vide, self.patient) = ((0.12, 0.0), false);
        use Morceau::*;
        let v: Vec<Morceau> = 'compose: { match autour {
            // Choisie au menu : elle passe tout de suite, puis une chute.
            Some(i) => match self.scenes[i].role {
                Role::Panne => vec![Scene(i), Calme(14.0), Chute],
                Role::Vie if self.scenes[i].histoire.is_some() => self.raconter(i),
                Role::Vie | Role::Travail | Role::Ouverture => { self.reste = 24.0; vec![Scene(i), Panne, Calme(16.0), Chute] }
                Role::Reparation => { if let Some(p) = self.scenes[i].repare { self.casser(p); (self.phare.depuis, self.phare.angle) = (9.0, self.phare.vise); } vec![Scene(i), Chute] }
                _ => vec![Scene(i)],
            },
            None => {
                let premier = if self.sauvegarde.sketchs == 0 { self.scenes.iter().position(|s| s.nom == "l_arrivee") } else { None };
                let arrivee = premier.is_some();
                let etiquette = premier.or_else(|| self.etiquette());
                self.sauvegarde.sketchs += 1;
                // De temps en temps, une grande histoire, du premier chapitre au dernier. Elle finit bien.
                if etiquette.is_none() { if let Some(i) = self.grande_histoire() { self.enregistrer(); let v = self.raconter(i); break 'compose v; } }
                // Une histoire sur quinze contient une scène rare, n'importe où. Une rare ne revient pas avant que les autres soient passées.
                let rare = if etiquette.is_none() && !self.court() && self.rng.n(15) == 0 { self.piocher(|s| s.rare) } else { None };
                let role = rare.map(|i| self.scenes[i].role);
                let debut = etiquette.or(rare.filter(|_| role == Some(Role::Vie))).or_else(|| self.occupation());
                self.enregistrer();
                let mut v: Vec<Morceau> = debut.map(Scene).into_iter().collect();
                // Des petites pannes, séparées par des temps de calme tous différents, puis la fin.
                let mut calmes = self.partager().into_iter();
                let d = calmes.next().unwrap_or(20.0);
                if arrivee { v.push(Calme(d)); } else { self.reste = d; }
                let calmes: Vec<f32> = calmes.collect();
                let ou = if role == Some(Role::Panne) { self.rng.n(calmes.len().max(1) as u32) as usize } else { 99 };
                for (k, d) in calmes.into_iter().enumerate() { v.extend([if k == ou { Choisie(rare.unwrap()) } else { Panne }, Calme(d)]); }
                // Deux fois sur trois, une catastrophe. Une fois sur trois, le phare tient.
                v.push(if role == Some(Role::Chute) { Choisie(rare.unwrap()) } else if self.rng.n(3) == 0 { Fin } else { Chute });
                v
            }
        } };
        self.programme = v.into();
        // S'il commence ailleurs (en barque, au lit...), il y est déjà quand le rideau s'ouvre.
        if let Some(Scene(i)) = self.programme.front() {
            // S'il vit sa vie, il y est déjà bien installé.
            let e = &self.scenes[*i].etapes;
            match e.first() {
                Some(Etape::Placer(x, y, p)) => (self.heros.x, self.heros.y, self.heros.pose) = (*x, *y, *p),
                Some(Etape::Marcher(l)) => {
                    let (x, haut) = self.ou(*l);
                    (self.heros.x, self.heros.haut) = (x, haut);
                    self.heros.y = if haut { GALERIE_Y } else { sol(x) };
                    for e in e { match e { Etape::Regarder(c) => self.heros.gauche = *c == Cote::Gauche, Etape::Pose(p, _) => { self.heros.pose = *p; break; } _ => {} } }
                }
                _ => {}
            }
        }
    }

    fn commencer(&mut self, i: usize) {
        // Une panne le surprend dans ce qu'il est en train de faire.
        let occupe = self.heros.pose;
        self.ranger();
        if self.scenes[i].role == Role::Panne && !matches!(occupe, Pose::Cache | Pose::Marche | Pose::Trot) { self.heros.pose = occupe; }
        self.courante = Some(i);
        self.bricole |= self.scenes[i].radio.is_some();
        self.etape = 0;
        self.chrono = 0.0;
        let mut l = vec![];
        let brut = self.scenes[i].etapes.clone();
        // Avant de réparer, il note la panne sur l'ardoise.
        if self.scenes[i].role == Role::Reparation && self.note.n < self.phare.compte {
            let g = self.rng.n(1_000_000); let duree = self.note.suivante(self.phare.panne, self.phare.compte, g).duree();
            l.extend([Etape::Marcher(Lieu::Ardoise), Etape::Regarder(Cote::Droite), Etape::Noter(g), Etape::Pose(Pose::Craie, duree)]);
        }
        self.sec = self.scenes[i].pluie == Some(false) && self.pluie();
        // Ce qui a été choisi au menu ne vaut que pour cette carte.
        if self.impose.is_some_and(|x| x.0 != i) { self.impose = None; }
        self.variante = 0;
        self.derouler(&brut, &mut l);
        self.impose = None;
        // Interrompu tout à l'heure, il revient au même endroit et continue.
        if self.calme() { if let Some((j, suite)) = self.coupee.take() { if j == i { l = suite; } } }
        self.etapes = l;
        // Une carte jouée d'office (annoncée, ou choisie au menu) sort aussi de sa pioche.
        let nom = &self.scenes[i].nom;
        if !self.sauvegarde.vus.contains(nom) { self.sauvegarde.vus.push(nom.clone()); }
        for x in self.scenes[i].sorte.clone() { if !self.sortes.contains(&x) { self.sortes.push(x); } }
        // L'œuf avance d'un chapitre à l'autre.
        if let Some((1, e)) = self.scenes[i].histoire { self.couvee = e; }
        self.recentes.push(i);
        if self.recentes.len() > 60 { self.recentes.remove(0); }
    }

    /// Une partie de pêche : ce qui mord, dans l'ordre. Une fois sur huit, pas un seul poisson.
    fn partie(&mut self, autres: &[(Objet, f32, Vec<Etape>)], encore: &[Etape]) -> Vec<Etape> {
        // Une histoire qui finit bientôt n'a pas le temps d'une longue partie.
        let n = if self.ambiance.and_then(|a| a.duree).is_some_and(|d| d < 90.0) { 2 } else if self.reste < 40.0 { 3 } else { 3 + self.rng.n(3) };
        self.prises = if self.rng.n(8) == 0 { 0 } else { 1 + self.rng.n(n - 1) };
        let mut sac: Vec<usize> = (0..autres.len()).collect(); let mut avant: Option<usize> = None;
        let (mut l, mut poissons) = (vec![], self.prises);
        for k in 0..n {
            l.extend([Etape::Regarder(Cote::Gauche), Etape::Pose(Pose::Peche, 1.6 + self.rng.n(20) as f32 / 10.0)]);
            // Autant de chances pour chaque ordre.
            if self.rng.n(n - k) < poissons { poissons -= 1; l.extend(crate::canne::poisson()); continue; }
            // Ce qu'il vient de rejeter remord volontiers.
            let i = match avant { Some(i) if self.rng.n(5) < 2 => i, _ => { let j = self.rng.n(sac.len().max(1) as u32) as usize; if sac.is_empty() { continue; } sac.remove(j) } };
            let (o, force, colere) = &autres[i];
            l.extend(crate::canne::autre(*o, *force, if avant == Some(i) { encore } else { colere }));
            avant = Some(i);
        }
        l
    }

    /// Tire au sort les variantes et déplie les répétitions.
    fn derouler(&mut self, brut: &[Etape], l: &mut Vec<Etape>) {
        for e in brut {
            match e {
                Etape::Hasard(v) => if !v.is_empty() { let k = self.rng.n(v.len() as u32) as usize; self.derouler(&v[k], l); },
                Etape::Raler => {
                    let l_ = [
                        vec![Etape::Pose(Pose::Trepigne, 0.2), Etape::Penser(Icone::Juron, 1.1)],
                        vec![Etape::Pose(Pose::Colere, 0.2), Etape::Penser(Icone::Juron, 1.0)],
                        vec![Etape::Pose(Pose::Poing, 1.2)],
                        vec![Etape::Pose(Pose::JetteCap, 1.5)],
                        vec![Etape::Pose(Pose::Trepigne, 1.2)],
                        vec![Etape::Pose(Pose::Poing, 0.2), Etape::Penser(Icone::Juron, 1.0)],
                    ];
                    let mut k = self.rng.n(l_.len() as u32) as usize;
                    if k == self.dernier_rale { k = (k + 1) % l_.len(); }
                    self.dernier_rale = k;
                    l.extend(l_[k].clone());
                }
                Etape::Evenement(v, normal) => match self.greffer(v, self.sec) {
                    Some(k) => { self.variante = k + 1; if let Some(x) = v[k].sorte { self.sortes.push(x); } self.derouler(&v[k].fait, l); }
                    None => self.derouler(normal, l),
                },
                Etape::Repeter(n, v) => for _ in 0..*n { self.derouler(v, l); },
                Etape::ParPoisson(n, v) => for _ in 0..self.prises.min(*n) { self.derouler(v, l); },
                Etape::Peche { autres, encore, fins, bredouille } => {
                    let suite = self.partie(autres, encore); self.derouler(&suite, l);
                    if self.prises == 0 { self.derouler(bredouille, l); continue; }
                    let mut n = self.rng.n(fins.iter().map(|f| f.0).sum::<u32>().max(1));
                    if let Some((_, v)) = fins.iter().find(|(p, _)| if n < *p { true } else { n -= p; false }) { self.derouler(v, l); }
                }
                e => l.push(e.clone()),
            }
        }
    }

    /// Une panne au hasard, tout de suite (touche E).
    pub fn evenement(&mut self) { if let Some(i) = self.piocher(|s| s.role == Role::Panne && !s.rare) { self.autour(i); } }

    /// Réaction à un clic. Une réparation, une panne en cours ou la chute ne s'interrompent pas.
    pub fn jouer(&mut self, nom: &str) -> bool {
        if self.rideau != Rideau::Ouvert || self.phare.panne.is_some() || self.scene().map_or(true, |s| !matches!(s.role, Role::Ouverture | Role::Vie | Role::Travail | Role::Clic)) && self.courante.is_some() { return false; }
        // Si on insiste, il s'agace de plus en plus, puis il s'enferme dans la tente.
        let nom = if nom != "coucou" { nom } else {
            if self.heros.pose == Pose::Cache { return false; }
            let n = if self.insiste.1 > 14.0 || self.insiste.0 >= 5 { 1 } else { self.insiste.0 + 1 }; self.insiste = (n, 0.0);
            ["coucou", "agace", "tres_agace", "furieux", "enferme"][n as usize - 1]
        };
        match self.scenes.iter().position(|s| s.nom == nom) {
            Some(i) => { self.commencer(i); true }
            None => false,
        }
    }

    /// Le menu, dans l'ordre du document des scripts.
    pub fn menu(&self) -> Vec<Choix> {
        let mut v: Vec<&Scene> = self.scenes.iter().filter(|s| !s.titre.is_empty() && !matches!(s.role, Role::Ouverture | Role::Clic)).collect();
        v.sort_by_key(|s| (s.rayon, match s.numero {
            // Le cadeau de Noël, écrit après les autres, suit le traîneau. « Attendre que ça passe » vient après le reste de la météo.
            180 => (89, 1), 36 => (80, 1), n => (n, 0),
        }));
        v.iter().map(|s| Choix { nom: s.nom.clone(), titre: s.titre.clone(), rayon: s.rayon, numero: s.numero, temps: s.greffes().iter().map(|g| g.si).collect() }).collect()
    }
    /// Ce qui se joue en ce moment, pour la page, séparé par des tabulations : l'état (0 rien, 1 une carte, 2 le rideau), le nom, le titre,
    /// le rayon, le numéro, l'événement (0 sans), l'étape, le nombre d'étapes, l'étape en clair, le nombre d'appuis et le dernier.
    pub fn maintenant(&self) -> String {
        let (n, quoi) = self.appuis;
        let etat = if matches!(self.rideau, Rideau::Ferme | Rideau::Noir) { 2 } else { self.courante.is_some() as u8 };
        let Some(s) = self.scene().filter(|_| etat == 1) else { return format!("{etat}\t\t\t0\t0\t0\t0\t0\t\t{n}\t{quoi}") };
        let mut e = self.etapes.get(self.etape).map(|e| format!("{e:?}")).unwrap_or_default();
        if e.chars().count() > 70 { e = e.chars().take(69).chain(['…']).collect(); }
        format!("1\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{e}\t{n}\t{quoi}", s.nom, s.titre, s.rayon as u8, s.numero, self.variante, (self.etape + 1).min(self.etapes.len()), self.etapes.len())
    }
    /// Vaut autre chose dès que `maintenant` change : la page n'est prévenue qu'à ce moment-là.
    pub fn repere(&self) -> (Option<usize>, usize, usize, bool, u32) { (self.courante, self.etape, self.variante, matches!(self.rideau, Rideau::Ferme | Rideau::Noir), self.appuis.0) }
    /// Joue tout de suite une scénette construite autour de la carte choisie.
    /// « le_bois », ou « le_bois 2 » pour son deuxième événement (0 : sans événement).
    pub fn montrer(&mut self, choix: &str) -> bool {
        let (nom, n) = choix.split_once(' ').map_or((choix, None), |(a, b)| (a, b.parse::<usize>().ok()));
        let Some(i) = self.scenes.iter().position(|s| s.nom == nom) else { return false };
        self.autour(i);
        self.impose = n.map(|n| (i, n));
        // Un événement qui demande un temps particulier vient avec lui.
        if let Some(c) = n.and_then(|n| self.scenes[i].greffes().get(n.wrapping_sub(1)).and_then(|g| g.si)) { self.imposer(c); self.accorder(i); }
        true
    }
    /// Le temps d'une carte choisie au menu, jusqu'au prochain rideau.
    fn imposer(&mut self, c: Ciel) {
        let a = Air::pour(c);
        self.tel_temps(a);
        if a.neige > 0.0 { self.blanc = 1.0; }
    }
    fn tel_temps(&mut self, a: Air) {
        self.temps_force = Some((a, self.temps_force.map_or(self.blanc, |f| f.1)));
        (self.meteo, self.air) = (a.meteo(), a);
    }
    /// Ni gel ni neige, et le sol est nu. Le reste du temps ne bouge pas.
    fn degeler(&mut self) {
        let a = self.air_voulu();
        let b = Air { gel: 0.0, neige: 0.0, verglas: 0.0, ..a };
        if a != b || self.blanc > 0.0 { self.tel_temps(b); self.blanc = 0.0; }
    }
    fn autour(&mut self, i: usize) {
        self.lever_de_rideau(Some(i));
        if let Some(h) = self.scenes[i].humeur { self.sauvegarde.humeur = 4 * h; }
        if let Some(n) = self.scenes[i].etiquettes { self.etiquettes = n; }
        if let Some(p) = self.scenes[i].pluie { if p != self.pluie() { self.meteo = if p { Meteo::Pluie } else { Meteo::Clair }; if self.ambiance.is_none() { self.changer_d_air(); } } }
        if let Some(c) = self.scenes[i].seulement { self.imposer(c); }
        if self.scenes[i].doux { self.degeler(); }
        if let Some(n) = self.scenes[i].radio { self.radio = n; }
        self.accorder(i);
    }
    /// Le jour et l'heure d'une saynète choisie au menu. Elle garde ceux de la maison, sauf si elle ne va pas sans les siens :
    /// une fête, une saison, un gel en plein été. Le temps suit alors ce jour-là : pas de givre au 14 juillet.
    fn accorder(&mut self, i: usize) {
        let v = *self.vrai.get_or_insert(self.temps);
        let (f, s) = (self.scenes[i].fete, self.scenes[i].saison);
        self.date_forcee = f.filter(|f| !v.est(*f)).map(|f| v.date(f)).or(s.filter(|s| *s != v.saison()).map(|s| v.jour_de(s)));
        if let (None, None, Some((a, _))) = (f, s, self.temps_force) {
            let voulue = if a.gel + a.neige > 0.0 { Some((Saison::Ete, Saison::Hiver)) } else if a.chaleur > 0.0 { Some((Saison::Hiver, Saison::Ete)) } else { None };
            self.date_forcee = voulue.filter(|x| x.0 == v.saison()).map(|x| v.jour_de(x.1));
        }
        if let Some(d) = self.date_forcee {
            let a = self.air_voulu();
            if v.au(d).saison() != Saison::Hiver { self.degeler(); } else if a.chaleur > 0.0 { self.tel_temps(Air { chaleur: 0.0, ..a }); }
        }
        let t = self.date_forcee.map_or(v, |d| v.au(d));
        // Presque toutes vont à toute heure : `moments` est réservé à celles qui ne vont pas sans la nuit ou sans le soleil.
        let m = &self.scenes[i].moments;
        self.heure_forcee = (!m.is_empty() && !m.contains(&t.moment())).then(|| match m[0] {
            Moment::Nuit => (t.coucher + 1.0).clamp(23.0, 23.9), Moment::Soir => t.coucher + 0.85, Moment::Matin => t.lever + 0.6, Moment::Jour => 13.0 });
        self.temps = Temps { heure: self.heure_forcee.unwrap_or(t.heure), ..t };
    }

    /// Pour --scene : joue la saynète tout de suite.
    pub fn forcer(&mut self, nom: &str) -> Result<(), String> {
        let Some(i) = self.scenes.iter().position(|s| s.nom == nom) else {
            let l: Vec<&str> = self.scenes.iter().map(|s| s.nom.as_str()).collect();
            return Err(format!("saynète « {nom} » inconnue. Disponibles : {}", l.join(", ")));
        };
        self.autour(i);
        self.programme.clear();
        self.rideau = Rideau::Ouvert;
        self.commencer(i);
        Ok(())
    }

    /// Sketch suivant : le rideau tombe tout de suite.
    pub fn passer(&mut self) { if matches!(self.rideau, Rideau::Ouvert | Rideau::Ouvre) { self.programme.clear(); self.tomber(false); } }
    fn tomber(&mut self, iris: bool) { self.rideau = Rideau::Ferme; self.rideau_t = 0.0; self.iris = iris; }

    fn calme(&self) -> bool { self.scene().is_some_and(|s| matches!(s.role, Role::Vie | Role::Travail)) }
    /// Ce qu'il fait quand il ne se passe rien : une fois sur quatre son travail, sinon sa vie.
    fn occupation(&mut self) -> Option<usize> {
        // Une fois sur deux, il reprend où il en était, mais une seule fois : `coupee` sera lue par commencer().
        if let Some((i, _)) = &self.coupee { if self.rng.n(10) < 5 && self.possible(&self.scenes[*i]) && self.recentes.iter().rev().take(6).filter(|&r| r == i).count() < 2 { return Some(*i); } }
        self.coupee = None;
        // Une journée a son rythme : une fois sur trois, et plus souvent la nuit, il fait ce qui va avec l'heure. Mais jamais ce qu'on a déjà vu il y a peu.
        let h = self.temps.moment();
        // Et jamais deux fois de suite.
        let encore = self.recentes.iter().rev().find(|&&i| matches!(self.scenes[i].role, Role::Vie | Role::Travail)).is_some_and(|&i| self.scenes[i].prefere.contains(&h));
        if !encore && self.rng.n(10) < if h == Moment::Nuit { 8 } else { 3 } {
            // Les derniers vus sont gardés d'une page ouverte à l'autre.
            let vus = &self.sauvegarde.vus; let vus = &vus[vus.len().saturating_sub(16)..];
            // La nuit, son lit le rappelle plus vite.
            let frais = &self.recentes[self.recentes.len().saturating_sub(if h == Moment::Nuit { 42 } else { 60 })..];
            let choix: Vec<usize> = (0..self.scenes.len()).filter(|i| { let s = &self.scenes[*i]; s.prefere.contains(&h) && self.possible(s) && !frais.contains(i) && !vus.contains(&s.nom) }).collect();
            if !choix.is_empty() { return Some(choix[self.rng.n(choix.len() as u32) as usize]); }
        }
        let r = if self.rng.n(4) == 0 { Role::Travail } else { Role::Vie };
        self.piocher(|s| s.role == r && !s.rare).or_else(|| self.piocher(|s| matches!(s.role, Role::Vie | Role::Travail) && !s.rare))
    }
    /// Un temps de calme : souvent court, parfois très long. On ne peut pas le deviner.
    fn attente(&mut self) -> f32 { let u = self.rng.n(1000) as f32 / 1000.0; 16.0 + 44.0 * u.powf(1.5) }
    /// Une minute à peine : rien qui traîne.
    fn court(&self) -> bool { self.ambiance.and_then(|a| a.duree).is_some_and(|d| d < 90.0) }
    /// Les temps de calme d'une scénette. Il y en a un de plus que de pannes.
    /// Une durée voulue change ce qui lui arrive, jamais sa vitesse : une minute, c'est une panne et la catastrophe.
    fn partager(&mut self) -> Vec<f32> {
        let duree = self.ambiance.and_then(|a| a.duree);
        let pannes = match duree {
            None => [2, 2, 2, 3, 3, 3, 4, 5],
            Some(d) if d < 90.0 => [1; 8],
            Some(d) if d < 150.0 => [1, 1, 2, 2, 2, 2, 2, 3],
            Some(d) if d < 210.0 => [2, 2, 2, 3, 3, 3, 4, 4],
            Some(d) if d < 270.0 => [2, 3, 3, 3, 4, 4, 4, 5],
            Some(_) => [3, 3, 4, 4, 4, 5, 5, 6],
        }[self.rng.n(8) as usize];
        let mut v: Vec<f32> = (0..=pannes).map(|_| self.attente()).collect();
        if let Some(d) = duree {
            // Une panne, sa réparation et le vide qui suit prennent environ 31 secondes, la note sur l'ardoise comprise ; la chute, le rideau et la fin d'un geste, 50.
            let libre = (d - 50.0 - 31.0 * pannes as f32).max(if self.court() { 3.2 } else { 3.0 } * v.len() as f32);
            // Chacun garde un minimum, le reste se partage au hasard.
            let (mini, total) = (if self.court() { 3.2 } else { 3.0 }, v.iter().sum::<f32>());
            let plus = libre - mini * v.len() as f32;
            for c in &mut v { *c = mini + plus * *c / total; }
        // Il prend le temps de noter chaque panne : le calme s'allonge d'autant, et garde ses deux tiers de l'histoire.
        } else { for c in &mut v { *c += 4.5; } }
        v
    }
    /// Entre deux scénettes, les traces s'usent, et la mouette oublie un peu.
    fn se_souvenir(&mut self) {
        let s = &mut self.sauvegarde;
        // Le cadeau attend Noël, aussi longtemps qu'il le faut.
        let noel = self.temps.noel();
        for t in &mut s.traces { if t.0 != Trace::Cadeau || !noel { t.1 = t.1.saturating_sub(1); } }
        s.traces.retain(|t| t.1 > 0 && (t.0 != Trace::Cadeau || noel));
        self.traces = s.traces.iter().map(|t| t.0).collect();
        self.etiquettes = s.traces.iter().find(|t| t.0 == Trace::Etiquettes).map_or(0, |t| t.1.min(4));
        (self.arrache, self.affublee) = (0, false);
        self.couvee = 0;
        if self.rng.n(6) == 0 { self.sauvegarde.humeur -= self.sauvegarde.humeur.signum(); }
        self.touche = None;
    }
    /// Une étiquette à arracher, tant qu'il en reste.
    fn etiquette(&self) -> Option<usize> { if self.etiquettes == 0 { None } else { self.scenes.iter().position(|s| s.etiquettes == Some(self.etiquettes) && self.possible(s)) } }
    /// Une grande histoire, une fois par jour au plus, et chacune son tour. Tous ses chapitres doivent pouvoir se jouer.
    fn grande_histoire(&mut self) -> Option<usize> {
        // Une date lointaine vient d'une horloge mal réglée : on ne l'attend pas.
        if (1..=4).contains(&(self.sauvegarde.des - self.temps.num)) || self.rng.n(8) > 0 { return None; }
        // Elle dure près de trois minutes.
        if self.ambiance.and_then(|a| a.duree).is_some_and(|d| d < 170.0) { return None; }
        let h = self.sauvegarde.histoire.0;
        let Some(i) = self.scenes.iter().position(|s| s.histoire == Some((h, 0))) else { self.sauvegarde.histoire = (0, 0); return None };
        if !self.scenes.iter().filter(|s| s.histoire.is_some_and(|x| x.0 == h)).all(|s| self.possible(s)) { return None; }
        (self.sauvegarde.histoire, self.sauvegarde.des) = ((h + 1, 0), self.temps.num + 1);
        Some(i)
    }
    /// Une grande histoire, à partir d'un de ses chapitres : un moment ordinaire entre deux, et une fin heureuse.
    fn raconter(&mut self, i: usize) -> Vec<Morceau> {
        let (h, e) = self.scenes[i].histoire.unwrap_or((0, 0));
        self.reste = 12.0 + self.rng.n(8) as f32; self.couvee = if h == 1 { e } else { 0 };
        let mut v = vec![Morceau::Scene(i)];
        for k in e + 1.. { let Some(j) = self.scenes.iter().position(|s| s.histoire == Some((h, k))) else { break }; let d = 12.0 + self.rng.n(10) as f32; v.extend([Morceau::Choisie(j), Morceau::Calme(d)]); }
        v.push(Morceau::Fin);
        v
    }
    /// La mouette est vexée de n points, ou contente si n est négatif.
    pub fn vexer(&mut self, n: i8) { self.sauvegarde.humeur = (self.sauvegarde.humeur - n).clamp(-5, 5); self.enregistrer(); }
    fn enregistrer(&self) { if self.persistant { self.sauvegarde.ecrire(); } }
    fn casser(&mut self, p: Panne) {
        let penchant = self.penchant();
        // Le bruit le réveille.
        if matches!(self.heros.pose, Pose::Dort | Pose::Hamac) { self.heros.pose = Pose::Surprise; }
        let f = &mut self.phare;
        // Une nouvelle panne pendant une réparation (la mouette récidive) ne compte qu'une fois.
        if f.panne.is_none() { f.compte += 1; }
        if p == Panne::Toit { f.toit_perdu = f.toit; }
        if p == Panne::Penche { f.vise = -0.24; }
        // Cassé net : le bas se remet d'aplomb, et le haut tombe bien à plat.
        if p == Panne::Casse { (f.vise, f.angle) = (-0.01, -0.01); }
        if p.tombe() { (f.depart, f.angle, f.vise) = (penchant, 0.0, 0.0); }
        f.panne = Some(p);
        f.depuis = 0.0;
        f.eteint = false;
        self.casses.push(p);
    }
    fn reparer(&mut self, n: u8) {
        let Some(p) = self.phare.panne else { return };
        let mut de = |max: u32| if n > 0 { n } else { 1 + self.rng.n(max) as u8 };
        match p {
            Panne::Ampoule => { let k = de(4); self.phare.teinte = if k > 2 { 0 } else { k }; }
            Panne::Vitres => {}
            // 9 : le courant est revenu tout seul.
            Panne::Courant => self.phare.scotch = n != 9,
            // 5 : le toit du moulin. 6 : le sien, de travers. 7 : le sien, comme avant.
            Panne::Toit => { let k = de(4); if k == 8 { self.phare.teinte = 3; } else { self.phare.essuyer(); } self.phare.toit = match k { 7 => 0, 8 => 1, k => k }; }
            Panne::Trou => { let k = de(2); self.phare.trou = k; }
            // 9 : le travail du pingouin, bien d'aplomb et sans étai.
            Panne::Penche => if n != 9 { self.phare.vise = -0.045; self.phare.etai = true; },
            Panne::Casse => self.phare.pansement = true,
            Panne::Ecroule | Panne::TombeG | Panne::TombeD | Panne::Explose | Panne::Degonfle | Panne::Carton | Panne::Saisi => {
                let f = self.phare;
                self.phare = Phare { refait: true, compte: f.compte, teinte: if f.teinte == 3 { 0 } else { f.teinte }, scotch: f.scotch, ..Phare::neuf() };
            }
        }
        self.phare.panne = None;
        self.phare.repare = 0.0;
    }

    /// Fin d'une saynète : on enchaîne, ou le rideau tombe en laissant tout en place.
    fn terminer(&mut self) {
        if let Some((1, e)) = self.scene().and_then(|s| s.histoire) { self.couvee = e + 1; }
        if self.programme.is_empty() { let i = self.iris; self.tomber(i); return; }
        self.courante = None;
        self.chrono = 0.0;
        self.ranger();
        // Une panne appelle sa réparation. Après tout le reste, il ne se passe rien pendant un moment, jamais le même.
        self.vide = (0.12, 0.0);
        if self.phare.panne.is_none() {
            let max = if self.court() { VIDE.1 / 2.0 } else { VIDE.1 };
            let mut u = || self.rng.n(1000) as f32 / 1000.0;
            let (d, q) = (VIDE.0 + (max - VIDE.0) * u(), u());
            self.vide = (d, d * (0.3 + q));
            self.patient = !self.court() && self.rng.n(2) == 0;
            if !self.heros.haut { self.heros.pose = [Pose::Debout, Pose::Morose, Pose::Debout, Pose::Croise, Pose::Morose, Pose::Debout][self.rng.n(6) as usize]; }
        }
    }

    pub fn avancer(&mut self, dt: f32) {
        self.t += dt;
        // Le vent souffle vers la gauche : il retourne les nuages et les emporte.
        self.derive += (dt * (1.0 - 5.0 * self.air.vent)) as f64;
        self.cap += dt as f64;
        self.rideau_t += dt;
        match self.rideau {
            Rideau::Ouvre if self.rideau_t > OUVRE => self.rideau = Rideau::Ouvert,
            Rideau::Ferme if self.rideau_t > if self.iris { FERME } else { FERME - 0.9 } => { self.rideau = Rideau::Noir; self.rideau_t = 0.0; self.courante = None; return; }
            Rideau::Noir => { if self.rideau_t > NOIR { self.lever_de_rideau(None); } return; }
            _ => {}
        }
        let f = &mut self.phare;
        f.depuis += dt;
        f.repare += dt;
        // Il bascule d'un coup, et se redresse à la force des bras.
        let v = if f.vise < f.angle { 0.9 } else { 0.16 };
        f.angle += (f.vise - f.angle).clamp(-dt * v, dt * v);
        self.suivre_attitude(dt);
        self.respirer(dt);
        self.ploufs.retain_mut(|p| { p.2 += dt; p.2 < 1.0 });
        // Le tampon laisse sa croix au moment où il touche.
        if self.effets.iter().any(|(e, t, _)| *e == Effet::Tampon && *t < 0.4 && t + dt >= 0.4) { if self.objets.get(&Objet::Inspecteur).is_some_and(|i| i.gauche) { self.refuse = true; } else { self.phare.croix += 1; } }
        if self.decale() {
            let d = (self.decalage.1 - self.decalage.0).clamp(-self.crepuscule * dt, self.crepuscule * dt);
            self.decalage.0 += d; self.temps.heure = (self.temps.heure + d).rem_euclid(24.0);
        }
        self.effets.retain_mut(|e| { e.1 += dt; e.1 < e.2 });
        for h in &mut self.habits { h.1 += dt; }
        self.note.vieillir(dt, self.heros.pose == Pose::Craie); self.insiste.1 += dt;
        if let Some(q) = &mut self.touche { q.1 += dt; if q.1 > q.0.duree() { self.touche = None; } }
        self.suivre_le_seau(dt); self.seches.1 += dt;
        // La dernière étiquette s'allonge : il recule.
        if self.heros.pose == Pose::Decolle { if let Some(x) = crate::huissier::recul(self) { self.heros.x = x; self.heros.y = sol(x); } }
        if let Some((x, _)) = crate::dominos::recule(self) { self.heros.x = x; self.heros.y = sol(x); }
        if let Some((x, y, haut)) = crate::nid::lui(self) { (self.heros.x, self.heros.y, self.heros.haut) = (x, y, haut); }
        // Le pingouin redresse le phare lui-même, cran par cran, et le laisse vraiment droit.
        if let Some(x) = crate::pingouin::avance(self) { if let Some(p) = self.objets.get_mut(&Objet::Pingouin) { (p.x, p.y, p.tx, p.ty, p.gauche) = (x, sol(x), x, sol(x), true); } }
        if self.phare.panne == Some(Panne::Penche) && crate::pingouin::droit(self) { self.reparer(9); }
        if let Some(a) = crate::bricoles::redresse(self) { (self.phare.angle, self.phare.vise) = (a, 0.0); }
        if let Some(a) = crate::pingouin::redresse(self) { (self.phare.angle, self.phare.vise) = (a, if self.phare.panne.is_none() { 0.0 } else { a }); }
        if let Some(x) = crate::balai::avance(self) { self.heros.x = x; self.heros.y = sol(x); }
        if let Some((x, y, g)) = crate::numeros::girouette(self) { (self.heros.x, self.heros.y, self.heros.gauche) = (x, y, g); }
        // Elle a mordu le poisson d'étoiles : c'est lui qui l'emmène.
        if let Some(p) = crate::vie::mordue(self) { if let Some(g) = self.objets.get_mut(&Objet::Goeland) { (g.x, g.y, g.tx, g.ty, g.v) = (p.x, p.y, p.x - 30.0, p.y, 0.0); } }
        if let Some((x, y)) = crate::degats::accroche(self) { (self.heros.x, self.heros.y) = (x, y); }
        if let Some((x, y)) = crate::bain::hauteur(self) { (self.heros.x, self.heros.y) = (x, y); }
        // Il vient vers nous à grands pas.
        if self.effet(Effet::Vitre).is_some() { self.heros.chemin += VITESSE * dt; }
        for a in self.objets.values_mut() {
            a.age += dt;
            if a.sous.is_none() && !a.arrive() {
                if (a.tx - a.x).abs() > 0.5 { a.gauche = a.tx < a.x; }
                vers(&mut a.x, &mut a.y, a.tx, a.ty, a.v * dt);
            }
        }
        let porteurs = self.objets.clone();
        // Le crabe porte l'œuf sur son dos, et la mouette le parapluie au-dessus d'elle.
        let dessus = [Objet::Oeuf, Objet::ParapluieVole];
        for (o, a) in self.objets.iter_mut() {
            if let Some(p) = a.sous.and_then(|s| porteurs.get(&s)) {
                a.x = p.x; a.y = p.y + if dessus.contains(&o) { -6.0 } else if matches!(o, Objet::Seau | Objet::Talkie) { 0.0 } else if *o == Objet::Medaille { 7.0 } else { 12.0 }; a.tx = a.x; a.ty = a.y;
            }
        }
        // Quand il lève la tête, la casquette part en arrière, et elle avec.
        if self.perchee { let leve = |p: Pose| if p == Pose::TeteEnLair { 1.0 } else { 0.0 }; let k = lisser(self.depuis / 0.22); let k = leve(self.heros.avant) * (1.0 - k) + leve(self.heros.pose) * k;
            let (x, y) = (self.heros.x + if self.heros.gauche { 2.8 } else { -2.8 } * k, self.heros.y - 47.0 + 1.7 * k); if let Some(g) = self.objets.get_mut(&Objet::Goeland) { (g.x, g.y, g.tx, g.ty) = (x, y, x, y); } }
        // Si elle est sur le toit quand il s'en va, elle part avec lui.
        if let Some((o, dx, dy)) = self.heros.suit {
            if let Some(a) = self.objets.get(&o) { self.heros.x = a.x + dx; self.heros.y = a.y + dy; }
        }
        if self.rideau == Rideau::Ferme { self.chrono += dt; return; }
        if self.courante.is_none() {
            // Le vide compte dans le calme d'avant la prochaine panne.
            let avant = self.chrono; self.chrono += dt; self.reste -= dt;
            if avant < self.vide.1 && self.chrono >= self.vide.1 { self.heros.gauche = !self.heros.gauche; }
            if self.chrono > self.vide.0 { match self.choisir() { Some(n) => self.commencer(n), None => { self.programme.clear(); self.tomber(true); } } }
            return;
        }
        if self.calme() {
            self.reste -= dt;
            // L'ennui n'attend pas la fin de ce qu'il fait. Seulement qu'il soit redescendu du phare.
            let libre = self.scene().is_some_and(|s| s.histoire.is_none() && !s.rare) && !self.heros.haut && self.heros.escalier <= 0.0 && self.objets.keys().filter(|o| !RESTENT.contains(o)).count() <= 1 && !self.etapes.iter().any(|e| matches!(e, Etape::Montrer(Objet::Bonhomme, ..))) && !self.effets.iter().any(|e| e.2 > 8.0) && self.charge.is_none() && self.seau.poissons == 0 && !self.perchee && self.heros.pose != Pose::Cache;
            if self.reste <= 0.0 && libre && !self.patient && !self.programme.is_empty() {
                let avant = &self.etapes[..self.etape.min(self.etapes.len())];
                let mut suite: Vec<Etape> = avant.iter().rev().find(|e| matches!(e, Etape::Marcher(_))).cloned().into_iter().collect();
                suite.extend(avant.iter().rev().find(|e| matches!(e, Etape::Regarder(_))).cloned());
                suite.extend_from_slice(&self.etapes[self.etape.min(self.etapes.len())..]);
                // S'il avait presque fini, inutile d'y revenir pour deux secondes.
                let reste: f32 = suite.iter().map(|e| match e { Etape::Pose(_, s) | Etape::Penser(_, s) | Etape::Parler(_, _, s) => *s, _ => 0.0 }).sum();
                self.coupee = if reste > 3.5 { self.courante.map(|i| (i, suite)) } else { None };
                if let Some(n) = self.choisir() { self.commencer(n); return; }
            }
        }
        let Some(e) = self.etapes.get(self.etape).cloned() else { self.terminer(); return; };
        let debut = self.chrono == 0.0;
        self.chrono += dt;
        if self.executer(e, debut, dt) { self.etape += 1; self.chrono = 0.0; self.bulle = None; }
    }

    /// Le temps voulu, tout de suite.
    fn changer_d_air(&mut self) { self.air = self.air_voulu(); self.plafond = self.air.plafond(); }
    /// L'air rejoint le temps qu'il fait : en quelques secondes, ou d'un coup de tempête.
    fn respirer(&mut self, dt: f32) {
        let but = self.air_voulu();
        let duree = if self.ambiance.is_none() || self.effet(Effet::Tempete).is_some() || self.effet(Effet::Eclaircie).is_some() { 1.0 } else { 8.0 };
        self.air.vers(&but, dt, duree); self.plafond += (but.plafond() - self.plafond).clamp(-dt / duree, dt / duree);
        // Quelques flocons ne font pas un tapis. Et tant qu'il gèle, la neige tombée reste.
        self.blanc = if self.air.neige > 0.05 { let tapis = self.tapis(); if self.blanc < tapis { (self.blanc + dt * self.air.neige / 90.0).min(tapis) } else { self.blanc } }
            else if self.air.gel > 0.5 { self.blanc } else { (self.blanc - dt / 600.0).max(0.0) };
        if self.recouvre { if let Some(d) = &mut self.degage { d.2 -= dt / 0.5; if d.2 <= 0.0 { (self.degage, self.recouvre) = (None, false); } } }
        self.mouille = (self.mouille + if self.ambiance.is_some_and(|a| a.air.pluie > 0.05) { dt / 60.0 } else { -dt / 1200.0 }).clamp(0.0, 1.0);
        self.souffle += dt * (0.16 + 0.39 * self.air.vent);
        self.houle += dt * (1.0 + 1.6 * self.air.vent);
        self.eclair.0 += dt;
        if self.air.orage > 0.5 {
            self.prochain_eclair -= dt;
            // Un seul éclair à la fois, jamais deux de suite rapprochés.
            if self.prochain_eclair <= 0.0 { self.eclair = (0.0, self.rng.n(400) as i32 * 20); self.prochain_eclair = 6.0 + self.rng.n(1200) as f32 / 100.0; }
        }
    }

    /// Renvoie vrai quand l'étape est finie.
    fn executer(&mut self, e: Etape, debut: bool, dt: f32) -> bool {
        let c = self.chrono;
        match e {
            Etape::Marcher(l) => return self.marcher(l, dt, false),
            Etape::Deneiger(l) => {
                let (x, h) = (lieu(l).0, &mut self.heros);
                let (a, b, _) = self.degage.unwrap_or((h.x, h.x, 1.0));
                h.pose = Pose::Pelle;
                h.gauche = x < h.x;
                let pas = (x - h.x).clamp(-17.0 * dt, 17.0 * dt);
                h.x += pas; h.chemin += pas.abs(); h.y = sol(h.x);
                let devant = h.x + pas.signum() * 9.0;
                (self.degage, self.recouvre) = (Some((a.min(devant), b.max(devant), 1.0)), false);
                return (x - h.x).abs() < 0.01;
            }
            Etape::Reneiger => self.recouvre = true,
            Etape::Trotter(l) => return self.marcher(l, dt, true),
            Etape::Pose(p, s) => { self.heros.pose = p; self.suivre_attitude(0.0); return c >= s; }
            Etape::Penser(i, s) => { self.dire(None, i, debut); return c >= duree_bulle(s); }
            Etape::Parler(o, i, s) => { self.dire(Some(o), i, debut); return c >= duree_bulle(s); }
            Etape::Heure(h) => { self.decalage.1 = h; return !self.decale(); }
            Etape::Soir => { let t = &self.temps; let d = t.coucher + 0.75 - t.heure; if d > 0.0 && t.heure > t.lever - 1.0 { self.decalage.1 = self.decalage.0 + d; self.crepuscule = d / 7.0; } }
            Etape::Raser => self.rase = true,
            Etape::Coller => self.affublee = true,
            Etape::Laisser(t) => { let v = &mut self.sauvegarde.traces; v.retain(|x| x.0 != t); v.push((t, 5)); if v.len() > 3 { v.remove(0); } if t == Trace::Cadeau && !self.traces.contains(&t) { self.traces.push(t); } self.enregistrer(); }
            Etape::Oublier(t) => { self.sauvegarde.traces.retain(|x| x.0 != t); self.traces.retain(|x| *x != t); self.enregistrer(); }
            Etape::Humeur(n) => { self.vexer(-n); }
            Etape::Piece | Etape::Demonter => { self.radio = if e == Etape::Piece { (self.radio + 1).min(4) } else { 0 }; }
            Etape::Suivre(o, dx, dy) => self.heros.suit = Some((o, dx, dy)),
            Etape::Lacher => self.heros.suit = None,
            Etape::Enlever(d) => self.enleves.push(d),
            Etape::Remettre(d) => self.enleves.retain(|e| *e != d),
            Etape::Habiller(h) => { self.habits.retain(|x| x.0 != h); self.habits.push((h, 0.0)); }
            Etape::Oter(h) => self.habits.retain(|x| x.0 != h),
            Etape::Noter(g) => self.note = self.note.suivante(self.phare.panne, self.phare.compte, g),
            Etape::Bois(n) => self.bois = self.bois.saturating_add_signed(n).min(9),
            Etape::Evenement(..) | Etape::Hasard(_) | Etape::Repeter(..) | Etape::Raler | Etape::Peche { .. } | Etape::ParPoisson(..) => {}
            Etape::AuSeau => { self.objets.remove(&Objet::Poisson); self.seau.poissons += 1; }
            Etape::Avaler => { if c < crate::canne::AVALE { return false; } self.seau.poissons = self.seau.poissons.saturating_sub(1); }
            Etape::Suspendre => { self.seau.poissons = self.seau.poissons.saturating_sub(1); self.seches = ((self.seches.0 + 1).min(5), 0.0); }
            Etape::Frire => self.friture = std::mem::take(&mut self.seau.poissons).max(1),
            Etape::Attendre(s) => return c >= s,
            Etape::Regarder(k) => self.heros.gauche = k == Cote::Gauche,
            Etape::Montrer(o, x, y) => { self.phare.decoiffe |= o == Objet::Toit && self.phare.panne.is_some_and(|p| p.tombe()); self.objets.insert(o, Acteur::en(x, y)); }
            Etape::Aller(o, x, y, v) => if let Some(a) = self.objets.get_mut(&o) { a.sous = None; a.tx = x; a.ty = y; a.v = v; },
            // La limite de temps évite qu'une saynète mal écrite reste bloquée.
            Etape::Rejoindre(o) => return c > 60.0 || self.objets.get(&o).map_or(true, |a| a.arrive()),
            Etape::Cacher(o) => { self.objets.remove(&o); }
            Etape::Accrocher(a, b) => if let Some(a) = self.objets.get_mut(&a) { a.sous = Some(b); },
            Etape::Decrocher(o) => if let Some(a) = self.objets.get_mut(&o) { a.sous = None; },
            Etape::Placer(x, y, p) => { let h = &mut self.heros; h.x = x; h.y = y; h.pose = p; h.haut = false; h.suit = None; }
            Etape::Glisser(x, y, v, p) => {
                let h = &mut self.heros;
                if matches!(p, Pose::Marche | Pose::Somnambule | Pose::Trot | Pose::Traine | Pose::Victoire) { h.chemin += v * dt; }
                h.pose = p;
                h.haut = false;
                h.suit = None;
                if (x - h.x).abs() > 0.5 { h.gauche = x < h.x; }
                return vers(&mut h.x, &mut h.y, x, y, v * dt) || c > 60.0;
            }
            Etape::Plouf(x, y) => if debut { self.ploufs.push((x, y, 0.0)); },
            Etape::Effet(Effet::Fleurit, _) => self.fleurie = Some(0.0),
            Etape::Effet(Effet::Aplatit, _) => self.aplatie = Some(0.0),
            // Presque rien : c'est fini, on range.
            Etape::Effet(f @ Effet::Gag(_), s) if s < 0.05 => self.effets.retain(|e| e.0 != f),
            Etape::Effet(f, s) => { if f == Effet::Arrache { (self.arrache, self.etiquettes) = (self.etiquettes, self.etiquettes.saturating_sub(1)); } if f == Effet::Tonnerre { self.eclair = (0.0, self.rng.n(400) as i32 * 20); self.prochain_eclair = self.prochain_eclair.max(9.0); } self.toit_nu |= f == Effet::Avalanche; self.effets.push((f, 0.0, s)); }
            Etape::Casser(p) => self.casser(p),
            Etape::Salir(k) => { self.phare.salete = k; self.casser(Panne::Vitres); }
            Etape::Reparer(n) => self.reparer(n),
            Etape::Porter(c) => { self.charge = Some(c); if c == Charge::Seau { self.seau.renverse = None; self.effets.retain(|e| e.0 != Effet::SeauEnTete); } }
            Etape::Poser => if self.charge.take() == Some(Charge::Seau) { self.poser_le_seau(); },
            Etape::RangerSeau => { let v = self.a_ranger(); let i = self.etape + 1; self.etapes.splice(i..i, v); }
            Etape::RenverserSeau => self.seau.renverse = Some(0.0),
            Etape::Percher => self.perchee = true,
            Etape::Envoler => { self.perchee = false; if let Some(g) = self.objets.get_mut(&Objet::Goeland) { (g.tx, g.ty) = PERCHOIR; g.v = 90.0; } }
            Etape::Echarpe => self.echarpe = true,
            Etape::Eteindre => self.phare.eteint = true,
            Etape::Allumer => { self.phare.eteint = false; self.phare.repare = 0.0; }
            Etape::Emporter => self.phare.emporte = true,
            Etape::Reposer => self.phare.emporte = false,
            Etape::Retourner => self.phare.retourne = !self.phare.retourne,
        }
        true
    }

    fn ou(&self, l: Lieu) -> (f32, bool) { if l == Lieu::Seau { (self.seau.x - crate::seau::BRAS_TENDU, false) } else { lieu(l) } }
    fn marcher(&mut self, l: Lieu, dt: f32, fuite: bool) -> bool {
        let (lx, haut) = self.ou(l);
        // Énervé, il marche plus vite.
        let vif = if self.phare.panne.is_some() { 1.3 + 0.4 * self.enerve() } else { 1.0 };
        let h = &mut self.heros;
        if h.escalier > 0.0 {
            h.escalier -= dt;
            if h.escalier <= 0.0 { h.haut = haut; h.pose = Pose::Debout; }
            return false;
        }
        let change = h.haut != haut;
        let cible = if change { PHARE_X } else { lx };
        h.pose = if fuite { Pose::Trot } else { Pose::Marche };
        if (cible - h.x).abs() > 0.5 { h.gauche = cible < h.x; }
        let y = |x: f32, haut: bool| if haut { GALERIE_Y } else { sol(x) };
        let d = cible - h.x;
        let pas = VITESSE * dt * vif * if fuite { 1.6 } else { 1.0 };
        let la = d.abs() <= pas;
        h.chemin += pas.min(d.abs());
        h.x = if la { cible } else { h.x + pas * d.signum() };
        h.y = y(h.x, h.haut);
        if la && change { h.escalier = 0.75; h.pose = Pose::Cache; h.y = y(h.x, haut); return false; }
        if la { h.pose = Pose::Debout; }
        la
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::temps::Reglages;

    fn temps(h: f32, d: (u32, u32), m: Meteo) -> Temps { Temps::maintenant(&Reglages { heure: Some(h), date: Some(d), meteo: Some(m), lieu: None }) }
    fn monde(h: f32, me: Meteo, g: u32) -> Monde {
        Monde::new(lire(INTEGREES).unwrap(), Sauvegarde { sketchs: 1, ..Default::default() }, temps(h, (6, 10), me), None, g * 104_729)
    }

    /// Chaque carte se termine vite, chaque panne casse, chaque réparation répare.
    #[test]
    fn les_cartes() {
        let noms = lire(INTEGREES).unwrap().into_iter().map(|s| s.nom).collect::<Vec<_>>();
        assert!(noms.iter().enumerate().all(|(i, n)| !noms[..i].contains(n)), "deux saynètes ont le même nom");
        for s in lire(INTEGREES).unwrap() {
            let (mut long, mut casse): (f32, bool) = (0.0, false);
            for graine in 1..14 {
                let mut m = monde(12.0, Meteo::Clair, graine);
                m.forcer(&s.nom).unwrap();
                let mut t = 0.0;
                while m.rideau == Rideau::Ouvert && m.courante.is_some() {
                    m.avancer(1.0 / 30.0);
                    t += 1.0 / 30.0;
                    assert!(t < if s.nom == "pecher" { 90.0 } else { 45.0 }, "{} bloquée à l'étape {} : {:?}", s.nom, m.etape, m.etapes.get(m.etape));
                }
                long = long.max(t);
                match s.role { Role::Panne => casse |= m.phare.panne.is_some() && !m.eclaire(), Role::Vie | Role::Travail => assert!(m.eclaire(), "{}", s.nom), Role::Reparation => assert!(m.eclaire(), "{} ne répare rien", s.nom), _ => {} }
            }
            println!("{:<22} {:?} {long:.1} s", s.nom, s.role);
            // Une réparation commence par la note sur l'ardoise, cinq secondes au plus.
            // Avec son événement au bout, une scène prend son temps. Une partie de pêche, c'est plusieurs prises.
            let max = if s.nom == "pecher" { 80.0 } else if s.rare { 45.0 } else { match s.role { Role::Ouverture => 8.0, Role::Vie | Role::Travail => 35.0, Role::Panne => 22.0, Role::Reparation => 24.0, Role::Clic => 12.0, Role::Chute => 29.0, Role::Fin => 32.0 } };
            assert!(long <= max, "{} dure {long:.1} s, maximum {max}", s.nom);
            // Une panne évitée de justesse, c'est permis, mais pas toujours.
            assert!(s.role != Role::Panne || casse && s.casse().is_some(), "{} ne casse rien", s.nom);
        }
    }

    /// Chaque événement greffé se joue jusqu'au bout, et une réparation répare toujours.
    #[test]
    fn les_greffes() {
        let mut total = 0;
        for s in lire(INTEGREES).unwrap() {
            for n in 0..s.greffes().len() {
                let mut m = monde(12.0, Meteo::Clair, 3 + n as u32);
                m.greffe = Some(n);
                m.forcer(&s.nom).unwrap();
                let mut t = 0.0;
                while m.rideau == Rideau::Ouvert && m.courante.is_some() {
                    m.avancer(1.0 / 30.0);
                    t += 1.0 / 30.0;
                    assert!(t < 90.0, "{} {n} bloquée à l'étape {} : {:?}", s.nom, m.etape, m.etapes.get(m.etape));
                }
                total += 1;
                match s.role { Role::Vie | Role::Travail | Role::Reparation => assert!(m.eclaire(), "{} {n} laisse le phare éteint", s.nom), _ => {} }
            }
        }
        println!("{total} événements joués");
        assert!(total >= 145);
    }

    /// L'encre sur son ciré reste aux scènes suivantes, jusqu'au rideau. Celle de la figure, il la garde aussi.
    #[test]
    fn la_tache_reste() {
        let mut m = monde(12.0, Meteo::Clair, 5);
        m.greffe = Some(0);
        m.forcer("l_encre").unwrap();
        for _ in 0..40 * 30 { if m.courante.is_none() { break; } m.avancer(1.0 / 30.0); }
        assert!(m.porte(Habit::Tache).is_some());
        m.ranger();
        assert!(m.porte(Habit::Tache).is_some(), "la tache disparaît entre deux scènes");
        m.lever_de_rideau(None);
        assert!(m.porte(Habit::Tache).is_none(), "le ciré est propre au début d'une nouvelle histoire");
    }

    /// La radio sort au hasard, parmi ses autres moments de vie : jamais deux fois dans la même scénette, et pas dans l'ordre.
    #[test]
    fn la_radio() {
        let mut m = monde(14.0, Meteo::Clair, 3);
        let (mut suite, mut ici, mut avant) = (vec![], 0, None);
        for _ in 0..(3600.0 * 10.0 * 10.0) as u32 {
            m.avancer(0.1);
            if m.rideau == Rideau::Noir { ici = 0; }
            if m.courante != avant { avant = m.courante; if let Some(n) = m.scene().and_then(|s| s.radio) { suite.push(n); ici += 1; assert!(ici <= 2, "deux fois dans la même scénette"); } }
        }
        println!("{} fois en dix heures : {suite:?}", suite.len());
        assert!((12..=90).contains(&suite.len()), "{}", suite.len());
        for n in 0..=4 { assert!(suite.contains(&n), "l'étape {n} ne sort jamais"); }
        let ordre = suite.windows(2).filter(|w| w[1] == (w[0] + 1) % 5).count();
        assert!(ordre * 2 < suite.len(), "elle avance encore dans l'ordre : {suite:?}");
        m.forcer("la_radio_repond").unwrap();
        assert_eq!(m.radio, 4);
    }

    /// Après l'huissier, il arrache une étiquette par scénette, dans l'ordre, dès le lever du rideau. Puis il n'en reste plus.
    #[test]
    fn les_etiquettes() {
        for graine in 1..12 {
            let mut m = monde(14.0, Meteo::Clair, graine);
            m.sauvegarde.traces = vec![(Trace::Etiquettes, 5)];
            for n in (0..=4).rev() {
                m.lever_de_rideau(None);
                assert_eq!(m.etiquettes, n);
                let suite = |m: &Monde| m.programme.iter().filter(|p| matches!(p, Morceau::Scene(i) if m.scenes[*i].etiquettes.is_some())).count();
                assert_eq!(suite(&m), (n > 0) as usize);
                if n == 0 { break; }
                while m.arrache == 0 { m.avancer(0.05); assert!(m.t < 20.0); }
                assert_eq!((m.arrache, m.etiquettes), (n, n - 1));
                // Rien ne le coupe avant qu'elle soit venue.
                while m.effet(Effet::Arrache).is_some_and(|q| q < 4.0) { m.avancer(0.05); assert!(m.phare.panne.is_none()); }
                assert_eq!(crate::huissier::au_front(&m), n == 1);
                while m.rideau == Rideau::Ouvert && m.scene().is_some_and(|s| s.etiquettes.is_some()) { m.avancer(0.05); }
                assert_eq!(m.affublee, n == 3);
            }
        }
        // Ailleurs, elles ne sortent jamais.
        let mut m = monde(14.0, Meteo::Clair, 7);
        for _ in 0..200 { let i = m.piocher(|_| true).unwrap(); assert!(m.scenes[i].etiquettes.is_none()); }
    }

    /// Un seul seau : il est toujours quelque part, il le retrouve où il l'a laissé, et il est à sa place au lever du rideau.
    #[test]
    fn le_seau() {
        for nom in ["arroser", "pecher", "l_oeuf_sur_la_pierre", "le_chateau_de_sable", "le_bernard_l_ermite"] {
            for graine in 1..6 {
                let mut m = monde(14.0, Meteo::Clair, graine);
                let i = m.scenes.iter().position(|s| s.nom == nom).unwrap();
                m.lever_de_rideau(None);
                assert_eq!((m.seau.x, m.seau.plein), (crate::seau::CHEZ_LUI, false));
                // Il l'avait laissé au bord de l'eau : il va le chercher là-bas.
                m.seau.x = 135.0; m.rideau = Rideau::Ouvert; m.commencer(i); m.reste = 99.0;
                let (mut pris, mut plein) = (false, false);
                while m.courante == Some(i) {
                    let avant = m.charge;
                    m.avancer(0.05);
                    if avant.is_none() && m.charge == Some(Charge::Seau) && !pris { pris = true; assert!((m.heros.x - 125.0).abs() < 2.0, "{nom} : {}", m.heros.x); }
                    plein |= m.seau.plein; assert!(m.t < 90.0, "{nom}");
                }
                assert!(pris && m.charge.is_none(), "{nom}");
                assert_eq!(plein, ["arroser", "l_oeuf_sur_la_pierre"].contains(&nom), "{nom}");
                if ["arroser", "l_oeuf_sur_la_pierre", "le_bernard_l_ermite"].contains(&nom) { assert_eq!(m.seau.x, crate::seau::CHEZ_LUI, "{nom}"); }
            }
        }
    }

    /// Une grande histoire par jour au plus. Les traces s'usent, et la mouette boude ou aide selon son humeur.
    #[test]
    fn l_ile_se_souvient() {
        let mut m = monde(14.0, Meteo::Clair, 5);
        let (j0, mut jour, mut avant, mut joues, mut rares, mut scenettes) = (m.temps.num, 0, None, vec![], 0, 0);
        let mut noir = false;
        while jour < 40 {
            m.avancer(0.1);
            assert!(m.sauvegarde.traces.len() <= 3 && m.sauvegarde.humeur.abs() <= 5);
            let n = m.rideau == Rideau::Noir;
            // Six scénettes par jour.
            if n && !noir { scenettes += 1; jour = scenettes / 6; m.temps.num = j0 + jour; }
            noir = n;
            if m.courante != avant { avant = m.courante; if let Some(s) = m.scene() { rares += s.rare as u32; if let Some(h) = s.histoire { if joues.last().map_or(true, |&(_, a)| a != h) { joues.push((jour, h)); } } } }
        }
        println!("{joues:?}, {rares} visites rares en {scenettes} scénettes");
        // Chaque grande histoire est racontée en entier, d'un seul trait, et chacune son tour.
        for w in joues.windows(2) {
            let ((ja, (ha, ea)), (jb, (hb, eb))) = (w[0], w[1]);
            assert!((jb, hb, eb) == (ja, ha, ea + 1) || (jb > ja && hb != ha && eb == 0), "{:?} puis {:?}", w[0], w[1]);
        }
        let racontees = joues.iter().filter(|j| j.1.1 == 0).count();
        assert!((6..=40).contains(&racontees), "{racontees}");
        assert!(rares <= 30, "{rares}");
        m.sauvegarde.traces = vec![(Trace::Epave, 2)];
        m.se_souvenir(); assert_eq!(m.traces, vec![Trace::Epave]);
        m.se_souvenir(); assert!(m.traces.is_empty());
        let peut = |m: &Monde, n: &str| m.scenes.iter().any(|s| s.nom == n && m.possible(s));
        for (h, boude, aide) in [(-4, true, false), (0, false, false), (4, false, true)] { m.sauvegarde.humeur = h; m.phare.panne = None; assert_eq!(peut(&m, "la_mouette_vexee"), boude, "{h}"); let i = m.scenes.iter().find(|s| s.nom == "la_mouette_frotte").unwrap(); assert_eq!(i.humeur.map(|x| if x > 0 { h >= 3 } else { h <= -3 }), Some(aide)); }
    }

    /// Rien ne revient trop vite : de nuit comme de jour, la même petite scène ne repasse presque jamais en dix minutes.
    #[test]
    fn sans_radoter() {
        for (h, d) in [(18.5, (12, 23)), (23.0, (6, 10)), (10.0, (6, 10)), (16.0, (10, 20)), (8.0, (3, 20))] {
            let (mut pire, mut nom, mut trop, mut total) = (0, String::new(), 0, 0);
            for g in 1..41 {
                let mut m = Monde::new(lire(INTEGREES).unwrap(), Sauvegarde { sketchs: 1, ..Default::default() }, temps(h, d, Meteo::Clair), None, g * 7919);
                let compte = |m: &Monde, r: &[Role]| m.scenes.iter().filter(|s| r.contains(&s.role) && m.possible(s)).count();
                if g == 1 { print!("{h} h le {}/{} : {} scènes de vie, {} pannes, {} chutes. ", d.1, d.0, compte(&m, &[Role::Vie, Role::Travail]), compte(&m, &[Role::Panne]), compte(&m, &[Role::Chute])); }
                let (mut quand, mut avant) = (std::collections::BTreeMap::<String, Vec<f32>>::new(), (None, 0));
                for k in 0..36_000 {
                    m.avancer(0.1);
                    let ici = (m.courante, m.scene().map_or(0, |s| s.role as u8));
                    if ici != avant { avant = ici; if let Some(s) = m.scene() { if matches!(s.role, Role::Vie | Role::Travail) { total += 1; let v = quand.entry(s.nom.clone()).or_default(); let t = k as f32 * 0.1; v.push(t); let n = v.iter().filter(|&&x| t - x < 600.0).count(); if n > pire { (pire, nom) = (n, s.nom.clone()); } if n > 1 && m.etapes.len() >= s.etapes.len() { trop += 1; } } } }
                }
            }
            println!("Au pire {pire} fois en dix minutes ({nom}), {trop} retours sur {total}");
            assert!(pire <= 3 && trop * 25 < total, "{nom} revient trop : {pire} fois en dix minutes, {trop} retours sur {total}");
        }
    }

    /// Il dort plus souvent la nuit, mais pas tout le temps. Et une panne le réveille.
    #[test]
    fn son_rythme() {
        let part = |h: f32| { let mut m = monde(h, Meteo::Clair, 9); let (mut dort, mut tout) = (0, 0); for _ in 0..(3600.0 * 3.0 * 10.0) as u32 { m.avancer(0.1); if m.rideau == Rideau::Ouvert { tout += 1; if matches!(m.heros.pose, Pose::Dort | Pose::Hamac) { dort += 1; assert!(m.phare.panne.is_none() || m.phare.depuis < 1.0 || m.scene().is_some_and(|s| s.role == Role::Chute), "il dort pendant une panne : {:?}, {:.1} s", m.scene().map(|s| &s.nom), m.phare.depuis); } } } dort as f32 / tout as f32 };
        let (jour, nuit) = (part(14.0), part(23.5));
        println!("il dort {:.0} % du temps le jour, {:.0} % la nuit", jour * 100.0, nuit * 100.0);
        assert!(nuit > jour && (0.06..0.35).contains(&nuit), "{jour} {nuit}");
    }

    /// Du calme, une panne quand on ne l'attend pas, une réparation, du calme... puis une catastrophe.
    #[test]
    fn les_scenettes() {
        for (h, me) in [(12.0, Meteo::Clair), (17.5, Meteo::Pluie), (23.0, Meteo::Pluie), (23.0, Meteo::Clair)] {
            let mut m = monde(h, me, 5);
            m.temps = temps(h, (12, 22), me);
            let dt = 1.0 / 30.0;
            // Pour chaque scénette : les cartes jouées, et le temps passé dans chacune.
            let (mut tous, mut un, mut avant): (Vec<Vec<(String, Role, f32)>>, Vec<(String, Role, f32)>, _) = (vec![], vec![], None);
            // Le vide entre deux événements compte avec le calme qu'il suit, ou qu'il précède.
            let calme = |r: Role| matches!(r, Role::Vie | Role::Travail); let mut rien = 0.0;
            while tous.len() < 120 {
                m.avancer(dt);
                if let Some(s) = m.scene() { if m.courante != avant { un.push((s.nom.clone(), s.role, if calme(s.role) { std::mem::take(&mut rien) } else { 0.0 })); } un.last_mut().unwrap().2 += dt; }
                else if m.rideau == Rideau::Ouvert { match un.last_mut() { Some(u) if calme(u.1) => u.2 += dt, _ => rien += dt } }
                avant = m.courante;
                if m.rideau == Rideau::Noir && !un.is_empty() { tous.push(std::mem::take(&mut un)); avant = None; }
            }
            println!("\n{h} h {me:?}");
            for l in &tous[..4] { println!("  {}", l.iter().map(|c| format!("{} {:.0}", c.0, c.2)).collect::<Vec<_>>().join(" > ")); }
            let (mut nombres, mut attentes, mut t) = ([0; 7], vec![], [0.0f32; 3]);
            let (mut grandes, mut heureuses, mut rares) = (0, 0, 0);
            for l in &tous {
                assert!(calme(l[0].1), "{l:?}");
                let fin = |r: Role| matches!(r, Role::Chute | Role::Fin);
                assert!(fin(l.last().unwrap().1) && l.iter().filter(|c| fin(c.1)).count() == 1, "{l:?}");
                let p = l.iter().filter(|c| c.1 == Role::Panne).count();
                // Une grande histoire : ses chapitres, dans l'ordre, et le phare tient.
                if m.scenes.iter().any(|s| s.histoire.is_some() && l.iter().any(|c| c.0 == s.nom)) {
                    let ch: Vec<_> = l.iter().filter_map(|c| m.scenes.iter().find(|s| s.nom == c.0).unwrap().histoire).collect();
                    assert!(ch.len() >= 3 && ch.iter().enumerate().all(|(k, x)| *x == (ch[0].0, k as u8)) && p == 0 && l.last().unwrap().1 == Role::Fin, "{l:?}");
                    grandes += 1; continue;
                }
                assert!((2..=5).contains(&p), "{p} pannes : {l:?}");
                heureuses += (l.last().unwrap().1 == Role::Fin) as u32;
                rares += l.iter().any(|c| m.scenes.iter().any(|s| s.rare && s.nom == c.0)) as u32;
                nombres[p] += 1;
                let mut a = 0.0;
                for (i, c) in l.iter().enumerate() {
                    if calme(c.1) { a += c.2; t[0] += c.2; continue; }
                    if c.1 == Role::Reparation { t[1] += c.2; continue; }
                    t[if fin(c.1) { 2 } else { 1 }] += c.2;
                    assert!(i > 0 && calme(l[i - 1].1), "deux ennuis d'affilée : {l:?}");
                    attentes.push(a); a = 0.0;
                }
            }
            let total: f32 = t.iter().sum();
            attentes.sort_by(f32::total_cmp);
            let q = |k: f32| attentes[(attentes.len() as f32 * k) as usize];
            println!("  moyenne {:.0} s ; quotidien {:.1} %, pannes et réparations {:.0} %, catastrophe {:.0} % ; pannes {nombres:?}", total / 120.0, t[0] / total * 100.0, t[1] / total * 100.0, t[2] / total * 100.0);
            println!("  attente avant un ennui : {:.0} s au moins, {:.0} s une fois sur deux, {:.0} s et plus une fois sur dix", q(0.0), q(0.5), q(0.9));
            println!("  {grandes} grandes histoires, {heureuses} fins heureuses, {rares} histoires avec une scène rare");
            assert!((25..=60).contains(&heureuses) && (1..=18).contains(&rares) && grandes <= 1, "{grandes} {heureuses} {rares}");
            // Une occupation commencée se voit : pas de clignotement d'une fraction de seconde.
            let breves = tous.iter().flatten().filter(|c| calme(c.1) && c.2 < 2.0).count();
            println!("  occupations de moins de 2 s : {breves}");
            assert!(breves == 0);
            // Mesuré sur 1500 histoires : 69,1 à 69,4 % de calme. Sur 120, le hasard en prend ou en donne un demi.
            assert!(t[0] > total * 0.68 && q(0.0) > 11.0 && q(0.9) > 1.4 * q(0.5));
            for w in tous.windows(2) { assert_ne!(w[0].last().unwrap().0, w[1].last().unwrap().0, "même chute deux fois de suite"); }
        }
    }

    #[test]
    fn toujours_de_quoi_jouer() {
        for h in 0..24 { for me in [Meteo::Clair, Meteo::Nuages, Meteo::Pluie] {
            let mut m = monde(12.0, me, 3);
            m.temps = temps(h as f32, (2, 3), me);
            let n = |f: &dyn Fn(&Scene) -> bool| m.scenes.iter().filter(|s| s.poids > 0 && f(s) && m.possible(s)).count();
            assert!(n(&|s| s.role == Role::Panne) >= 14 && n(&|s| s.role == Role::Vie) >= 7 && n(&|s| s.role == Role::Travail) >= 6, "{h} h {me:?} : {}", n(&|s| s.role == Role::Vie));
            for p in [Panne::Ampoule, Panne::Vitres, Panne::Courant, Panne::Toit, Panne::Trou, Panne::Penche] { assert!(n(&|s| s.repare == Some(p)) >= if p == Panne::Vitres { 1 } else { 2 }, "{p:?}"); }
            assert!(n(&|s| s.role == Role::Chute) >= 6);
        } }
    }

    #[test]
    fn le_menu() {
        let mut m = monde(12.0, Meteo::Clair, 2);
        assert!(m.scenes.iter().all(|s| !matches!(s.role, Role::Panne | Role::Chute | Role::Vie | Role::Travail) || !s.titre.is_empty()), "une carte sans titre");
        for n in m.menu().into_iter().map(|c| c.nom) {
            assert!(m.montrer(&n), "{n}");
            for _ in 0..45 { m.avancer(1.0 / 30.0); }
            assert_eq!(m.scene().map(|s| s.nom.clone()), Some(n));
        }
        assert!(m.montrer("la_boum") && m.heure_forcee.is_some());
        assert!(!m.montrer("inconnue"));
        m.passer();
        for _ in 0..90 { m.avancer(1.0 / 30.0); }
        assert!(m.heure_forcee.is_none());
    }

    /// Une scène se joue à toute heure, et choisie au menu elle garde l'heure et le temps de la maison. Celles-ci seulement ne vont pas
    /// sans la nuit (une lumière, des étoiles, un lit) ou sans le soleil.
    #[test]
    fn l_heure_de_la_maison() {
        let (nuit, jour) = (["l_etoile_filante", "la_constellation", "l_aurore", "le_nouvel_an", "le_quatorze_juillet", "le_bouquet_final", "le_traineau", "la_veillee",
            "le_somnambule", "la_boum", "les_papillons_de_nuit", "l_autre_phare"], ["l_arc_en_ciel", "le_coup_de_soleil"]);
        for (h, exclues) in [(22.0, &jour[..]), (13.0, &nuit[..])] {
            let mut m = monde(h, Meteo::Clair, 6);
            m.recevoir(Ambiance::lire("nuages 0.12\nvoile 1\ngel 1"));
            for s in m.scenes.iter().cloned().collect::<Vec<_>>() {
                if s.titre.is_empty() { continue; }
                assert!(m.montrer(&s.nom));
                assert_eq!(m.heure_forcee.is_some(), exclues.contains(&s.nom.as_str()), "{} à {h} h", s.nom);
                let degel = s.doux || m.date_forcee.is_some() && m.temps.saison() != Saison::Hiver;
                assert_eq!(m.temps_force.is_some(), s.seulement.is_some() || degel, "{} change le temps", s.nom);
            }
        }
    }

    /// Une fête ou une saison choisie au menu apporte son soleil et son temps, et on peut la rejouer. Ensuite, la maison reprend sa place.
    #[test]
    fn un_autre_jour() {
        // Le 27 décembre à 19 h il fait nuit, le 14 juillet il fait jour.
        let mut m = monde(19.0, Meteo::Clair, 6);
        m.temps = temps(19.0, (12, 27), Meteo::Clair);
        m.recevoir(Ambiance::lire("nuages 0.12\ngel 1")); m.blanc = 0.5;
        for _ in 0..2 {
            assert!(m.montrer("le_quatorze_juillet"));
            assert_eq!((m.date_forcee, m.heure_forcee, m.temps.moment()), (Some((7, 14)), Some(23.0), Moment::Nuit));
            assert!(m.air.gel == 0.0 && m.blanc == 0.0);
        }
        assert!(m.montrer("la_glace") && m.temps.saison() == Saison::Ete && m.heure_forcee.is_none() && m.air.gel == 0.0);
        // Trente degrés n'arrivent pas en décembre, ni la neige en août.
        assert!(m.montrer("l_oeuf_sur_la_pierre") && m.temps.saison() == Saison::Ete && m.blanc == 0.0);
        assert!(m.montrer("astiquer") && (m.temps.md(), m.temps.heure) == ((12, 27), 19.0) && m.air.gel == 1.0 && m.blanc == 0.5);
        // Pas de lavande à arroser sous la neige, ni d'aurore derrière les nuages.
        m.temps = temps(19.0, (12, 27), Meteo::Clair); m.vrai = None;
        m.recevoir(Ambiance::lire("nuages 0.9\nneige 1\ngel 1")); m.blanc = 0.8;
        for n in ["arroser", "les_papillons_de_nuit", "le_chateau_de_sable", "les_canetons", "le_coup_de_soleil", "l_aurore"] {
            let i = m.scenes.iter().position(|s| s.nom == n).unwrap();
            let s = m.scenes[i].clone();
            assert!(!m.possible(&s), "{n} sous la neige");
            assert!(m.montrer(n) && m.air.gel == 0.0 && m.air.neige == 0.0 && (m.blanc == 0.0) == s.doux && m.date_forcee.is_none(), "{n}");
        }
        assert!(m.montrer("astiquer") && m.air.neige == 1.0 && m.blanc == 0.8);
        m.temps = temps(12.0, (8, 5), Meteo::Clair); m.vrai = None;
        assert!(m.montrer("la_luge") && m.temps.saison() == Saison::Hiver);
        assert!(m.montrer("la_baleine 2") && m.temps.saison() == Saison::Hiver && m.air.gel == 1.0);
        assert!(m.montrer("la_baleine 1") && m.temps.saison() == Saison::Ete);
    }

    /// Chaque scène du menu se rejoue sans événement, ou avec celui qu'on veut, et la page sait lequel. Il ne vaut que pour elle.
    #[test]
    fn les_versions() {
        let mut m = monde(12.0, Meteo::Clair, 5);
        for c in m.menu() {
            assert!(c.numero > 0, "{} sans numéro", c.nom);
            for n in 0..=c.temps.len() {
                assert!(m.montrer(&format!("{} {n}", c.nom)));
                for _ in 0..45 { m.avancer(1.0 / 30.0); }
                let dit = m.maintenant();
                let d: Vec<&str> = dit.split('\t').collect();
                assert_eq!((d.len(), d[0], d[1], d[5].parse()), (11, "1", c.nom.as_str(), Ok(n)), "{dit}");
                assert!(m.impose.is_none());
                if let Some(t) = n.checked_sub(1).and_then(|n| c.temps[n]) { assert!(m.temps_force.is_some(), "{} {n} sans son temps ({t:?})", c.nom); }
            }
        }
    }

    /// Les nuages avancent d'un pas régulier, même après des heures et quand l'heure change.
    #[test]
    fn les_nuages_glissent() {
        let mut m = monde(12.0, Meteo::Clair, 4);
        m.derive = 40_000.0;
        let x = |m: &Monde| (m.derive * 2.0).rem_euclid(680.0) as f32;
        let mut avant = x(&m);
        for i in 0..600 {
            if i % 60 == 0 { m.temps = temps(12.0 + i as f32 / 3600.0, (6, 10), Meteo::Clair); }
            m.avancer(1.0 / 60.0);
            let (p, d) = (x(&m), x(&m) - avant);
            if m.rideau == Rideau::Ouvert && d.abs() < 100.0 { assert!((d - 2.0 / 60.0).abs() < 0.001, "pas de {d}"); }
            avant = p;
        }
        assert!(m.t < 60.0);
    }

    /// Pas un nuage là où Hestia Weather n'en montre pas : ciel clair, ciel voilé, brouillard. Il y en a sinon.
    #[test]
    fn les_nuages_de_weather() {
        for (t, n) in [("nuages 0.08", 0.0), ("nuages 0.12\nvoile 1", 0.0), ("nuages 0\nbrume 1", 0.0)] { assert_eq!(Ambiance::lire(t).air.couvert(), n, "{t}"); }
        assert!(Ambiance::lire("nuages 0.2").air.couvert() > 3.0 && Ambiance::lire("nuages 0.4").air.couvert() > 5.0);
        // Le ciel n'est bouché que par temps couvert ou sous ce qui tombe.
        for (t, a, b) in [("nuages 0.4", 0.0, 0.0), ("nuages 0.7", 0.0, 0.0), ("nuages 0.12,voile 1", 0.0, 0.0), ("nuages 0.6,pluie 0.4", 0.7, 0.9), ("nuages 0.75,pluie 0.9", 0.7, 0.9), ("nuages 0.85", 1.0, 1.0), ("nuages 1,pluie 0.8", 1.0, 1.0), ("nuages 0.9,neige 1", 1.0, 1.0), ("code 3,couvert 60", 1.0, 1.0)] { let p = Ambiance::lire(t).air.plafond(); assert!((a..=b).contains(&p), "{t} : {p}"); }
    }

    /// Le ciel couvert s'installe peu à peu, en huit secondes, et se retire de même. Au démarrage, il est déjà là.
    #[test]
    fn le_ciel_se_couvre_en_douceur() {
        let mut m = carte("nuages 0.95", 3); assert_eq!(m.plafond, 1.0);
        for (t, but) in [("nuages 0.08", 0.0), ("nuages 1,pluie 0.8", 1.0)] {
            m.recevoir(Ambiance::lire(t));
            for i in 0..270 { let avant = m.plafond; m.avancer(1.0 / 30.0); assert!((m.plafond - avant).abs() < 0.005); if i == 120 { assert!((0.4..0.6).contains(&m.plafond), "{t} : {}", m.plafond); } }
            assert!((m.plafond - but).abs() < 1e-3, "{t} : {}", m.plafond);
        }
    }

    #[test]
    fn le_premier_sketch_est_l_arrivee() {
        let mut m = Monde::new(lire(INTEGREES).unwrap(), Sauvegarde::default(), temps(12.0, (6, 10), Meteo::Clair), None, 9);
        for _ in 0..60 { m.avancer(1.0 / 30.0); }
        assert_eq!(m.scene().unwrap().nom, "l_arrivee");
    }

    fn carte(texte: &str, g: u32) -> Monde {
        let a = Ambiance::lire(texte);
        Monde::new(lire(INTEGREES).unwrap(), Sauvegarde { sketchs: 1, ..Default::default() }, temps(12.0, (6, 10), Meteo::Clair), Some(a), g * 7919)
    }

    /// De 1 à 5 minutes : la durée voulue est tenue, avec toujours une panne au moins et une seule catastrophe.
    /// Entre deux événements, il ne se passe rien pendant une à dix secondes, et ce n'est jamais pareil.
    #[test]
    fn des_moments_de_rien() {
        let (mut vides, mut v, mut tout) = (vec![], 0.0f32, 0.0);
        for graine in 1..6 {
            let mut m = monde(14.0, Meteo::Clair, graine);
            for _ in 0..36_000 {
                m.avancer(1.0 / 30.0);
                if m.rideau != Rideau::Ouvert { v = 0.0; continue; }
                tout += 1.0 / 30.0;
                if m.courante.is_none() { v += 1.0 / 30.0; assert!(m.bulle.is_none() && m.effets.iter().all(|e| matches!(e.0, Effet::Gag(g) if g.reste()))); } else if v > 0.0 { if v > 0.3 { vides.push(v); } v = 0.0; }
            }
        }
        let (mini, maxi, somme) = (vides.iter().copied().fold(99.0, f32::min), vides.iter().copied().fold(0.0, f32::max), vides.iter().sum::<f32>());
        println!("{} vides, de {mini:.1} à {maxi:.1} s, {:.1} s en moyenne, {:.0} % du temps", vides.len(), somme / vides.len() as f32, 100.0 * somme / tout);
        assert!(mini > 0.9 && maxi < 10.3 && maxi - mini > 7.0 && somme / tout > 0.12);
    }
    #[test]
    fn la_duree_choisie() {
        for d in [60.0f32, 120.0, 180.0, 240.0, 300.0] {
            let mut m = carte(&format!("duree {d}\nnuages 0.2"), 3);
            let (mut durees, mut t, mut pannes, mut min_pannes, mut avant) = (vec![], 0.0f32, 0, 9, None);
            while durees.len() < 80 {
                m.avancer(1.0 / 30.0);
                t += 1.0 / 30.0;
                if m.courante != avant { if m.scene().is_some_and(|s| s.role == Role::Panne) { pannes += 1; } avant = m.courante; }
                if m.rideau == Rideau::Noir && t > 5.0 { durees.push(t); min_pannes = min_pannes.min(pannes); (t, pannes) = (0.0, 0); }
            }
            durees.sort_by(f32::total_cmp);
            let moyenne = durees.iter().sum::<f32>() / 80.0;
            println!("voulu {d:.0} s : moyenne {moyenne:.0} s, de {:.0} à {:.0} s, {min_pannes} panne(s) au moins", durees[4], durees[75]);
            assert!((moyenne - d).abs() < d * 0.12, "{d} s voulues, {moyenne} s en moyenne");
            // Seules les grandes histoires, qui ont besoin de temps, se passent de panne.
            assert!(min_pannes >= 1 || d >= 170.0);
        }
    }

    /// Quelques flocons ne font pas un tapis, et la neige tombée reste tant qu'il gèle.
    #[test]
    fn la_neige_reste() {
        let mut m = carte("nuages 0.8,neige 0.15", 3);
        for _ in 0..9000 { m.avancer(1.0 / 30.0); }
        assert!((0.3..0.45).contains(&m.blanc), "{}", m.blanc);
        m.recevoir(Ambiance::lire("nuages 1,neige 2,gel 1"));
        for _ in 0..3600 { m.avancer(1.0 / 30.0); }
        assert!(m.blanc > 0.95);
        m.recevoir(Ambiance::lire("nuages 0.1,gel 1"));
        for _ in 0..9000 { m.avancer(1.0 / 30.0); }
        assert!(m.blanc > 0.95 && m.air.neige == 0.0);
        m.recevoir(Ambiance::lire("nuages 0.1"));
        for _ in 0..9000 { m.avancer(1.0 / 30.0); }
        assert!(m.blanc < 0.6);
    }

    /// La vraie météo arrive en douceur, sans couper la scénette, et les cartes la suivent.
    #[test]
    fn la_vraie_meteo() {
        let mut m = carte("nuages 0.1", 2);
        for _ in 0..200 { m.avancer(1.0 / 30.0); }
        let (scene, gris) = (m.scene().map(|s| s.nom.clone()), m.gris());
        m.recevoir(Ambiance::lire("nuages 1\npluie 1\norage 1\nvent 0.8"));
        m.avancer(1.0 / 30.0);
        assert!(m.gris() - gris < 0.2 && m.pluie() && m.scene().map(|s| s.nom.clone()) == scene);
        let mut eclairs = 0;
        for _ in 0..1800 { m.avancer(1.0 / 30.0); if m.eclair.0 == 0.0 || m.eclair.0 < 1.0 / 60.0 { eclairs += 1; } }
        assert!(m.gris() > 0.9 && m.air.vent > 0.75 && (3..=10).contains(&eclairs), "{eclairs} éclairs en une minute");
        // La neige s'accumule tant qu'elle tombe, et ne disparaît pas d'un coup.
        m.recevoir(Ambiance::lire("nuages 1\nneige 1"));
        for _ in 0..3600 { m.avancer(1.0 / 30.0); }
        assert!(m.neige_au_sol() == 1.0 && m.meteo == Meteo::Nuages);
        m.recevoir(Ambiance::lire("nuages 0.1"));
        for _ in 0..900 { m.avancer(1.0 / 30.0); }
        assert!(m.neige_au_sol() > 0.9 && m.flocons() == 0.0);
    }

    /// En vigilance orange ou rouge, la foudre et le coup de vent ne sont plus des gags.
    #[test]
    fn pas_de_blague_sur_le_danger() {
        let n = |t: &str| { let m = carte(t, 1); m.scenes.iter().filter(|s| s.prudente && m.possible(s)).count() };
        assert_eq!((n("orage 1\npluie 1"), n("orage 1\npluie 1\nprudence 1")), (5, 0));
        let m = carte("orage 1\npluie 1\nprudence 1", 1);
        assert!(m.scenes.iter().filter(|s| s.role == Role::Panne && m.possible(s)).count() >= 12);
        let foudre = |m: &Monde| m.poids(m.scenes.iter().position(|s| s.nom == "la_foudre").unwrap());
        assert_eq!(foudre(&carte("orage 1", 1)), 4 * foudre(&carte("nuages 0", 1)));
    }

    /// Un gag de neige, de canicule ou de brume n'attend que son temps ; choisi au menu, il l'apporte et le remporte.
    #[test]
    fn les_gags_du_temps() {
        let noms = ["deneiger", "le_bonhomme_de_neige", "le_parapluie_retourne", "l_oeuf_sur_la_pierre", "perdu_dans_la_brume", "le_mauvais_bateau",
            "le_casque", "le_linge_au_vent", "l_arc_en_ciel", "le_patinage", "compter_l_orage", "l_etoile_filante", "la_langue", "la_douche", "le_nuage_a_moustache", "le_coup_de_soleil"];
        let joue = |t: &str, neige: bool| {
            let mut m = carte(t, 1);
            if neige { for _ in 0..3600 { m.avancer(1.0 / 30.0); } }
            m.temps = temps(12.0, (2, 3), m.meteo);
            m.objets.clear(); // le bonhomme, s'il l'a déjà fait
            noms.iter().filter(|n| m.scenes.iter().any(|s| s.nom == **n && m.possible(s))).map(|n| n.to_string()).collect::<Vec<_>>()
        };
        assert_eq!(joue("nuages 0.5", false), [""; 0]);
        assert_eq!(joue("nuages 0.1", false), ["le_coup_de_soleil"]);
        assert_eq!(joue("nuages 0.9", false), ["le_nuage_a_moustache"]);
        assert_eq!(joue("nuages 0.5\nvent 0.9", false), ["le_linge_au_vent"]);
        assert_eq!(joue("nuages 0.5\ngel 1", false), ["le_patinage"]);
        assert_eq!(joue("nuages 1\ngrele 1", false), ["le_casque"]);
        assert_eq!(joue("nuages 1\norage 1", false), ["compter_l_orage"]);
        assert_eq!(joue("nuages 0.9\nneige 1", true), ["deneiger", "le_bonhomme_de_neige", "la_langue"]);
        assert_eq!(joue("nuages 1\npluie 1\nvent 0.9", false), ["le_parapluie_retourne", "le_linge_au_vent", "la_douche"]);
        assert_eq!(joue("nuages 0.1\nchaleur 1", false), ["l_oeuf_sur_la_pierre"]);
        assert_eq!(joue("brume 1", false), ["perdu_dans_la_brume", "le_mauvais_bateau"]);
        for t in ["vent 0.9", "gel 1", "grele 1", "orage 1", "pluie 1"] { assert!(joue(&format!("nuages 0.5\n{t}\nprudence 1"), false).is_empty(), "{t}"); }
        assert!(joue("nuages 0.1\nchaleur 1\nprudence 1", false).is_empty() && joue("nuages 0.9\nneige 1\nprudence 1", true).is_empty());
        let mut m = carte("nuages 0.1", 1);
        assert!(m.montrer("deneiger") && m.temps_force.is_some());
        m.passer();
        for _ in 0..90 { m.avancer(1.0 / 30.0); }
        assert!(m.temps_force.is_none());
    }

    /// L'arc-en-ciel attend la fin d'une averse, l'étoile filante une nuit claire.
    #[test]
    fn apres_la_pluie_et_la_nuit() {
        let peut = |m: &Monde, n: &str| m.scenes.iter().any(|s| s.nom == n && m.possible(s));
        let mut m = carte("nuages 1\npluie 1", 1);
        for _ in 0..1800 { m.avancer(1.0 / 30.0); }
        m.temps = temps(12.0, (2, 3), m.meteo);
        assert!(!peut(&m, "l_arc_en_ciel"));
        m.recevoir(Ambiance::lire("nuages 0.3"));
        assert!(peut(&m, "l_arc_en_ciel") && !peut(&m, "l_etoile_filante"));
        for _ in 0..40_000 { m.avancer(1.0 / 30.0); }
        m.temps = temps(12.0, (2, 3), m.meteo);
        assert!(!peut(&m, "l_arc_en_ciel"));
        m.temps = temps(23.0, (2, 3), m.meteo);
        assert!(peut(&m, "l_etoile_filante") && !peut(&m, "le_coup_de_soleil"));
    }

    /// Le Nouvel An ne vient que ces deux nuits-là ; choisi au menu, il apporte sa date avec lui.
    #[test]
    fn le_nouvel_an_a_sa_date() {
        let mut m = carte("nuages 0.1", 1);
        let an = |m: &Monde| m.scenes.iter().any(|s| s.nom == "le_nouvel_an" && m.possible(s));
        for (h, j, oui) in [(23.0, (12, 31), true), (0.5, (1, 1), true), (13.0, (1, 1), false), (23.0, (1, 2), false)] { m.temps = temps(h, j, m.meteo); assert_eq!(an(&m), oui, "{h} {j:?}"); }
        assert!(m.montrer("le_nouvel_an") && m.date_forcee == Some((12, 31)));
        m.passer();
        for _ in 0..90 { m.avancer(1.0 / 30.0); }
        assert!(m.date_forcee.is_none());
    }

    #[test]
    fn la_soupe_part_avec_la_casserole() {
        let mut m = monde(12.0, Meteo::Clair, 1);
        let mut refaire = |p: Panne, n: u8| { m.phare.panne = Some(p); m.reparer(n); (m.phare.toit, m.phare.teinte) };
        // 8 : la casserole pleine. 1 : la casserole vide. 3 : un autre toit.
        assert_eq!(refaire(Panne::Toit, 8), (1, 3));
        assert_eq!(refaire(Panne::Toit, 3), (3, 0));
        refaire(Panne::Toit, 8);
        assert_eq!(refaire(Panne::Ecroule, 1), (0, 0));
        // La lampe rose, elle, survit à un nouveau toit.
        refaire(Panne::Ampoule, 1);
        assert_eq!(refaire(Panne::Toit, 1), (1, 1));
    }

    #[test]
    fn un_message_mal_ecrit() {
        let a = Ambiance::lire("pluie 9\nvent NaN\nneige\nbidule 3\nduree 5\nlatitude 45\nnuages -2");
        assert_eq!((a.air.pluie, a.air.vent, a.air.neige, a.air.nuages, a.duree, a.lieu), (2.0, 0.0, 0.0, 0.0, Some(60.0), None));
    }

    #[test]
    fn periodes_et_soleil() {
        let j = |d: (u32, u32), f: Fete| temps(12.0, d, Meteo::Clair).est(f);
        assert!(j((1, 1), Fete::NouvelAn) && j((12, 31), Fete::NouvelAn) && !j((6, 1), Fete::NouvelAn) && j((1, 6), Fete::Noel) && !j((1, 7), Fete::Noel));
        // Chaque fête et chaque saison choisie au menu tombe bien le jour qu'elle apporte.
        let t = temps(12.0, (6, 1), Meteo::Clair);
        for f in [Fete::NouvelAn, Fete::Chandeleur, Fete::SaintValentin, Fete::PremierAvril, Fete::Paques, Fete::Musique, Fete::QuatorzeJuillet, Fete::Halloween, Fete::Noel, Fete::ChangementHeure] { assert!(j(t.date(f), f), "{f:?} {:?}", t.date(f)); }
        for sud in [false, true] { for s in [Saison::Printemps, Saison::Ete, Saison::Automne, Saison::Hiver] { let t = Temps { sud, ..t }; let d = t.jour_de(s); assert_eq!(Temps { sud, ..temps(12.0, d, Meteo::Clair) }.saison(), s, "{d:?}"); } }
        // Pâques et le dernier dimanche de mars, sur des années connues.
        for (an, p, h) in [(2024, (3, 31), (3, 31)), (2025, (4, 20), (3, 30)), (2026, (4, 5), (3, 29)), (2027, (3, 28), (3, 28)), (2038, (4, 25), (3, 28))] {
            let t = Temps { num: chrono::Datelike::num_days_from_ce(&chrono::NaiveDate::from_ymd_opt(an, 1, 1).unwrap()), ..t };
            assert_eq!((t.date(Fete::Paques), t.date(Fete::ChangementHeure)), (p, h), "{an}");
        }
        let (l, c) = crate::temps::soleil(356.0, 1.0, (43.3, 5.4)); // Marseille, le 22 décembre : vers 8h05 et 17h05
        assert!((l - 8.08).abs() < 0.2 && (c - 17.1).abs() < 0.2, "{l} {c}");
    }
}
