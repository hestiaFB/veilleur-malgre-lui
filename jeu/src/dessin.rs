//! Compose l'image, du fond vers l'avant.
use crate::annee;
use crate::decor::*;
use crate::lumiere::Lumiere;
use crate::monde::*;
use crate::pinceau::*;
use crate::scenes::*;
use crate::{bulles, effets, fins, heros, hiver, memoire, memorables, rares, vie, visiteurs};
use macroquad::prelude::*;

/// Grain de papier et textures, créés une fois.
pub struct Atelier { grain: Texture2D }
impl Atelier {
    pub fn new() -> Self {
        let n = 256u16;
        let mut o = Vec::with_capacity(n as usize * n as usize * 4);
        for i in 0..(n as i32 * n as i32) { let g = hasard(i * 3 + 1) + hasard(i * 7 + 5) - 1.0; let c = if g > 0.0 { 255 } else { 0 }; o.extend([c, c, c, (g.abs() * 19.0) as u8]); }
        let grain = Texture2D::from_rgba8(n, n, &o);
        grain.set_filter(FilterMode::Linear);
        Atelier { grain }
    }
}

/// Le cadrage : 480 de large, et la hauteur qui va avec l'écran. Sur un téléphone tenu droit, on se rapproche du rocher.
pub fn cadrer(l: f32, h: f32) -> Vue {
    let r = l / h;
    let (w, haut) = if r >= 480.0 / 226.0 { (226.0 * r, 226.0) } else if r >= 1.2 { (480.0, 480.0 / r) } else { let w = (480.0 * (r / 1.2).sqrt()).max(320.0); (w, w / r) };
    let xc = if w < 480.0 { 236.0 } else { 240.0 };
    // Ce qu'on gagne ou perd en hauteur se partage entre le ciel et la mer.
    let d = haut - 270.0;
    let y0 = if d < 0.0 { -d * 0.62 } else { -d * 0.6 };
    Vue { x0: xc - w / 2.0, y0, x1: xc + w / 2.0, y1: y0 + haut }
}

/// Le milieu de l'image. La vue ne s'approche jamais : l'île et le phare restent en entier à l'écran.
pub fn milieu(v: &Vue) -> Vec2 { vec2((v.x0 + v.x1) * 0.5, (v.y0 + v.y1) * 0.5) }

/// Force du grain de papier selon la largeur affichée : rien jusqu'à 1000 points, entier à partir de 1400.
fn grain(largeur: f32) -> f32 { lisse((largeur - 1000.0) / 400.0) }

/// Plan fixe : le cadrage ne dépend que de la fenêtre.
pub fn tout(m: &Monde, at: &Atelier, v0: &Vue) {
    let l = &Lumiere::new(m);
    // Une scène rare peut reculer, s'approcher, ou tout retourner.
    let (w, v) = &memorables::regard(m, v0);
    decor_entier(*w, || decor(m, l, v));
    let v = v0;
    memorables::autour(m, l, v);
    rares::vitre(m, l, v);
    memorables::ecran(m, l, v);
    // Vignette douce, puis grain de papier.
    let (w_, h) = (v.x1 - v.x0, v.y1 - v.y0);
    let (n, z) = (alpha(mix(l.devant, BLACK, 0.3), 0.20), alpha(l.devant, 0.0));
    rect(v.x0, v.y0, w_, h * 0.24, P::V(v.y0, n, v.y0 + h * 0.24, z));
    rect(v.x0, v.y0, w_ * 0.13, h, P::H(v.x0, n, v.x0 + w_ * 0.13, z)); rect(v.x1 - w_ * 0.13, v.y0, w_ * 0.13, h, P::H(v.x1 - w_ * 0.13, z, v.x1, n));
    decor_entier(*w, || bulles::bulle(m, &memorables::regard(m, v0).1));
    vider();
    // Le grain ne va qu'aux grandes images : sur un téléphone ou dans une petite carte, il salit le dessin.
    let grain = grain(screen_width());
    if grain > 0.0 {
        // Un point de grain par point de l'écran, même très fin.
        let t = 256.0 * w_ / (screen_width() * screen_dpi_scale().max(1.0));
        let (nx, ny) = ((w_ / t).ceil() as i32, (h / t).ceil() as i32);
        for i in 0..nx { for j in 0..ny { draw_texture_ex(&at.grain, v.x0 + i as f32 * t, v.y0 + j as f32 * t, alpha(WHITE, grain), DrawTextureParams { dest_size: Some(vec2(t, t)), ..Default::default() }); } }
    }
    effets::rideau(m, v, *w);
    vider();
}
fn decor(m: &Monde, l: &Lumiere, v: &Vue) {
    if m.gag(Gag::Boule).is_some() { let (a, b, c, d) = (v.x0 - 400.0, v.x1 - v.x0 + 800.0, v.y0 - 400.0, v.y1 + 400.0); rect(a, c, b, HORIZON - c, P::V(0.0, l.ciel[0], HORIZON, l.ciel[4])); rect(a, HORIZON, b, d - HORIZON, P::V(HORIZON, l.mer[0], 262.0, l.mer[2])); }
    ciel(m, l, v);
    voile(m, l, v);
    effets::artifice(m);
    nuages(m, l, v);
    effets::arc_en_ciel(m, v);
    effets::etoiles(m, v);
    effets::compte(m);
    hiver::aurore(m, v);
    vie::constellation(m);
    annee::ciel_de_fete(m, l);
    lointain(m, l, v);
    mer(m, l, v);
    if effets::vidange(m) == 0.0 { voilier(m, l, v); }
    annee::passage(m, l, v);
    let loin = (1.0 - l.nuit) * (1.0 - l.gris * 1.6).max(0.0);
    if loin > 0.05 {
        // Des goélands au loin.
        for i in 0..5 {
            let a = m.t * 0.07 + i as f32 * 0.16 + if i > 2 { 2.6 } else { 0.0 };
            let (x, y) = (240.0 + a.cos() * 215.0, 66.0 + (a * 2.3).sin() * 20.0 + (i % 3) as f32 * 8.0);
            let b = (m.t * 4.4 + i as f32 * 1.7).sin() * 1.5;
            let c = alpha(l.devant, 0.75 * loin);
            courbe(vec2(x - 4.6, y - b), vec2(x - 2.0, y - 1.8 - b * 0.3), vec2(x, y), 0.4, 0.9, c); courbe(vec2(x, y), vec2(x + 2.0, y - 1.8 - b * 0.3), vec2(x + 4.6, y - b), 0.9, 0.4, c);
        }
    }
    brume(m, l, v);
    crate::greffes::derriere(m, l, v);
    for o in visiteurs::DERRIERE { if let Some(a) = m.objets.get(&o) { visiteurs::objet(m, l, o, a); } }
    memoire::traces_loin(m, l);
    memorables::derriere(m, l, v);
    rares::ile_voisine(m, l, |l| ile(m, l));
    // L'île et tout ce qu'elle porte. Il arrive qu'elle bouge.
    if !memorables::sans_ile(m) { avec(fins::ile(m) * memorables::ile(m), || ile(m, l)); }
    memorables::apres_ile(m, l, v);
    memoire::traces_eau(m, l);
    rares::touche(m, l);
    let zap = m.effet(Effet::Zap).is_some();
    if let Some(a) = m.objets.get(&Objet::Grue) { visiteurs::objet(m, l, Objet::Grue, a); }
    brume_devant(m, l, v);
    eclats(m, l);
    for (x, y, t) in &m.ploufs {
        let k = 1.0 - t;
        for i in 0..18 {
            // Chaque goutte a son élan et sa taille.
            let g = i + (*x as i32) * 19;
            let d = (hasard(g) - 0.5) * 2.0;
            let h = (1.0 - d.abs() * 0.7) * (12.0 + hasard(g + 3) * 14.0);
            let q = (t * (1.0 + hasard(g + 5) * 0.4)).min(1.0);
            let r = (0.7 + hasard(g + 7) * 1.5) * (1.0 - q * 0.5);
            ovale(x + d * 17.0 * q, y - (q * 3.1416).sin() * h, r, r * 1.25, alpha(l.c(0xf0fbff), (1.0 - q).sqrt()));
        }
        forme(&(0..=12).map(|i| { let u = i as f32 / 6.0 - 1.0; vec2(x + u * 8.0, y - (1.0 - u * u) * 11.0 * (t * 3.1416).sin() * (0.7 + 0.3 * (i as f32 * 2.4).sin())) }).collect::<Vec<_>>(), alpha(l.c(0xe4f6fc), 0.8 * k));
        for r in [14.0, 8.0] { ovale(*x, *y, r * t + 1.0, (r * t + 1.0) * 0.26, alpha(l.c(0xffffff), 0.5 * k)); }
    }
    crate::choc::devant(m, l);
    crate::autre_phare::devant(m, l);
    faisceau(m, l);
    // La décharge : tout s'éteint autour de lui, et il passe devant tout le monde.
    if zap { effets::penombre(m, v); avec(if m.heros.haut { pivot(m) } else { en(0.0, 0.0) }, || heros::dessiner(m, l)); }
    effets::devant_scene(m, l, v);
    crate::greffes::devant(m, l, v);
    memorables::devant(m, l, v);
    effets::intemperies(m, l, v);
    if !memorables::sans_premier_plan(m) { devant(m, l, v); }
    crate::geants::heure(m, l, v);
}

/// L'île, du rocher aux fleurs du premier plan.
fn ile(m: &Monde, l: &Lumiere) {
    crate::sport::derriere(m, l);
    rocher(m, l);
    pin(m, l);
    maison(m, l);
    crate::jeux::derriere(m, l);
    crate::corde::derriere_phare(m, l);
    if crate::sport::planque(m) { heros::dessiner(m, l); }
    phare(m, l);
    let zap = m.effet(Effet::Zap).is_some();
    if m.heros.haut && !zap { avec(pivot(m), || heros::dessiner(m, l)); }
    garde_corps(m, l);
    vie::etabli(m, l);
    camp(m, l);
    crate::canne::seches(m, l);
    verglas(m, l);
    annee::saison(m, l);
    annee::stalactites(m, l);
    annee::decor_de_fete(m, l);
    annee::guirlande_de_fete(m, l);
    effets::pied_arc_en_ciel(m);
    halo_feu(m, l);
    memoire::traces(m, l);
    crate::huissier::collees(m, l);
    crate::seau::pose(m, l);
    crate::canne::posee(m, l);
    fins::saisie(m, l);
    for o in RESTENT { if let Some(a) = m.objets.get(&o) { visiteurs::objet(m, l, o, a); } }
    // La mouette dort sur le tableau, qui est derrière lui : elle aussi.
    let perchee = m.objets.get(&Objet::Goeland).filter(|g| au_tableau(g));
    if let Some(g) = perchee { visiteurs::objet(m, l, Objet::Goeland, g); }
    crate::corde::derriere_lui(m, l);
    // Au sol, le héros passe devant les objets posés, mais derrière le feu.
    let h = &m.heros;
    if !h.haut && !zap && !rares::absent(m) && !memorables::a_part(m) && !crate::sport::cache(m) && !crate::sport::planque(m) {
        if h.pose == Pose::Adosse && m.effet(Effet::Vacille).is_some() { avec(en(h.x, h.y) * rot(m.penchant()) * en(-h.x, -h.y), || heros::dessiner(m, l)); }
        // Le phare lui est tombé dessus, mais il y avait une fenêtre.
        else if traverse(m) { let y = h.y - 15.0; coupe(y, || heros::dessiner(m, l)); fenetre(l, h.x, y); }
        else { avec(memorables::corps(m), || heros::dessiner(m, l)); }
    }
    hiver::buee(m, l);
    feu(m, l);
    hiver::roussi(m, l);
    for (o, a) in &m.objets { if !visiteurs::DERRIERE.contains(o) && !RESTENT.contains(o) && !SUR_L_EAU.contains(o) && *o != Objet::Dominos && !(*o == Objet::Goeland && perchee.is_some()) { visiteurs::objet(m, l, *o, a); } }
    crate::huissier::arrachee(m, l);
    effets::silhouette(m, l);
    annee::effets(m, l);
    plantes(m, l);
    if let Some(a) = m.objets.get(&Objet::Crabe).filter(|_| crate::crabe::vedette(m)) { crate::crabe::crabe(m, l, a); }
    // Ses dominos sont si petits que la lavande les cacherait.
    if let Some(a) = m.objets.get(&Objet::Dominos) { visiteurs::objet(m, l, Objet::Dominos, a); }
    fins::sur_l_ile(m, l);
    crate::greffes::sur_l_ile(m, l);
    memorables::sur_l_ile(m, l);
    crate::balai::devant(m, l);
    crate::pingouin::devant(m, l);
    crate::journal::devant(m, l);
    crate::meche::devant(m, l);
    crate::nid::devant(m, l);
    crate::crachat::devant(m, l);
    crate::sport::sur_l_ile(m, l);
    crate::soleil::chute(m, l);
    crate::soleil::devant(m);
}
/// Elle est posée sur le tableau, ou s'y pose. Ailleurs, elle passe devant lui.
fn au_tableau(g: &Acteur) -> bool { (g.tx, g.ty) == PERCHOIR && (g.x - g.tx).hypot(g.y - g.ty) < 14.0 }
/// Ce qui flotte devant l'île, et ne la suit pas.
const SUR_L_EAU: [Objet; 1] = [Objet::Grue];

/// Il est debout au milieu du phare couché.
fn traverse(m: &Monde) -> bool { m.phare.panne == Some(Panne::TombeG) && m.phare.depuis > 0.94 && (186.0..288.0).contains(&m.heros.x) && m.heros.y > 200.0 }
/// Le cadre de la fenêtre, autour de sa taille.
fn fenetre(l: &Lumiere, x: f32, y: f32) {
    arrondi(x - 11.0, y - 1.6, 22.0, 3.6, 1.4, l.c(0xfffcec)); rect(x - 9.6, y + 0.9, 19.2, 1.1, l.o(0xe8d8bc));
    for (dx, dy, a) in [(-12.6, 0.4, 0.5), (12.4, 0.2, -0.4)] { avec(en(x + dx, y + dy) * rot(a), || arrondi(-2.0, -1.2, 4.0, 2.4, 0.4, l.c(0xd08e6c))); }
}

/// Carte jouée par un clic en (x, y).
pub fn cible(m: &Monde, x: f32, y: f32) -> Option<&'static str> {
    if let Some(g) = m.objets.get(&Objet::Goeland) { if (x - g.x).abs() < 12.0 && (y - g.y + 4.0).abs() < 13.0 { return Some("moquerie"); } }
    if (x - m.heros.x).abs() < 11.0 && y < m.heros.y + 3.0 && y > m.heros.y - 36.0 { return Some("coucou"); }
    if (x - PHARE_X).abs() < 17.0 && (56.0..208.0).contains(&y) { return Some("l_ampoule"); }
    if y > HORIZON && (!(110.0..=372.0).contains(&x) || y > 246.0) { return Some("la_baleine"); }
    None
}
