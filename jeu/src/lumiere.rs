//! La lumière : ce que l'heure et le temps font à chaque couleur.
//! Les tons de base viennent de la carte Hestia Weather (licence MIT, voir LICENCES-TIERS.md).
use crate::monde::Monde;
use crate::pinceau::*;
use macroquad::prelude::*;

#[derive(Clone, Copy)]
struct Tons { ciel: [u32; 5], mer: [u32; 3], loin: [u32; 3], nuage: [u32; 2], clair: u32, ombre: u32, orbe: [u32; 2], halo: u32, devant: u32 }
const JOUR: Tons = Tons { ciel: [0x5f8abb, 0x81aed3, 0xb0d3e0, 0xe6eed9, 0xfff3cf], mer: [0x9cc8cd, 0x5c9ab2, 0x33658c], loin: [0xc3cfe0, 0xa9b9d2, 0x93a5c2], nuage: [0xfffae6, 0xc9d9e4], clair: 0xffffff, ombre: 0xe2e0e6, orbe: [0xffffef, 0xffe28c], halo: 0xfff4c5, devant: 0x38474c };
const AUBE: Tons = Tons { ciel: [0x6a70a8, 0x9a8fc0, 0xcfa6bd, 0xefc0ae, 0xfde3bd], mer: [0xe6bdb4, 0x9d8db0, 0x555e90], loin: [0xc7a3bd, 0xae90b4, 0x937da6], nuage: [0xffe2cc, 0xb69cbd], clair: 0xffe0cc, ombre: 0xc8a8c4, orbe: [0xfff8d8, 0xffc890], halo: 0xffd9b0, devant: 0x3b3650 };
const SOIR: Tons = Tons { ciel: [0x5a4c74, 0x8d6089, 0xcf7a82, 0xf8ad76, 0xffd98e], mer: [0xeda884, 0x966a86, 0x4b4068], loin: [0xc47685, 0x996687, 0x78597a], nuage: [0xfec89f, 0x9a6a8c], clair: 0xffdcb8, ombre: 0xd09ab4, orbe: [0xfff4ac, 0xf7914e], halo: 0xffb27a, devant: 0x362b3c };
const NUIT: Tons = Tons { ciel: [0x25263f, 0x33365a, 0x44467a, 0x5a5a90, 0x7270a4], mer: [0x5c5f94, 0x3b3f6d, 0x1f2140], loin: [0x575a8e, 0x4a4d7d, 0x3f4169], nuage: [0x6f73a8, 0x43466f], clair: 0x7a80c0, ombre: 0x6268a4, orbe: [0xfffcf0, 0xede4c8], halo: 0xa7aef1, devant: 0x1a1a25 };
const PLUIE: Tons = Tons { ciel: [0x585c69, 0x6f7486, 0x8f92a0, 0xa9abb4, 0xbdbec2], mer: [0x9aa3ae, 0x6a7888, 0x434d60], loin: [0x8b8e9e, 0x7b7e8f, 0x6b6d7d], nuage: [0x9ea1ae, 0x6b6f80], clair: 0xc4c8d6, ombre: 0xa6a9bd, orbe: [0xffffef, 0xffedad], halo: 0xfefcf9, devant: 0x282a30 };
const PLUIE_NUIT: Tons = Tons { ciel: [0x1d1f2f, 0x2a2c42, 0x373a56, 0x464967, 0x555877], mer: [0x484c6b, 0x303450, 0x1a1c30], loin: [0x3f4263, 0x373a57, 0x2f314b], nuage: [0x505478, 0x31344f], clair: 0x666b98, ombre: 0x525682, orbe: [0xfffcf0, 0xede4c8], halo: 0xa7aef1, devant: 0x14141d };

pub struct Lumiere { pub ciel: [Color; 5], pub mer: [Color; 3], pub loin: [Color; 3], pub nuage: [Color; 2], clair: Color, ombre: Color, pub orbe: [Color; 2], pub halo: Color, pub devant: Color, pub nuit: f32, pub gris: f32 }

impl Lumiere {
    pub fn new(m: &Monde) -> Self {
        let t = &m.temps;
        let cles = [(t.lever - 1.1, NUIT), (t.lever - 0.1, AUBE), (t.lever + 1.3, JOUR), (t.coucher - 1.4, JOUR), (t.coucher - 0.1, SOIR), (t.coucher + 1.0, NUIT)];
        let (mut a, mut b, mut k) = (NUIT, NUIT, 0.0);
        for w in cles.windows(2) { if t.heure >= w[0].0 && t.heure < w[1].0 { a = w[0].1; b = w[1].1; k = lisse((t.heure - w[0].0) / (w[1].0 - w[0].0)); } }
        let nuit = 1.0 - lisse(((t.heure - (t.lever - 1.1)) / 1.0).min((t.coucher + 1.0 - t.heure) / 1.1));
        let gris = m.gris();
        let f = |s: fn(&Tons) -> u32| mix(mix(hex(s(&a)), hex(s(&b)), k), mix(hex(s(&PLUIE)), hex(s(&PLUIE_NUIT)), nuit), gris);
        let b = |c: Color| mix(c, Color::new(c.r * 0.3, c.g * 0.32, c.b * 0.42, c.a), crate::degats::noir_partout(m));
        let f = |s: fn(&Tons) -> u32| b(f(s));
        let nuit = nuit.max(crate::degats::noir_partout(m));
        Lumiere {
            ciel: [f(|t| t.ciel[0]), f(|t| t.ciel[1]), f(|t| t.ciel[2]), f(|t| t.ciel[3]), f(|t| t.ciel[4])],
            mer: [f(|t| t.mer[0]), f(|t| t.mer[1]), f(|t| t.mer[2])],
            loin: [f(|t| t.loin[0]), f(|t| t.loin[1]), f(|t| t.loin[2])],
            nuage: [f(|t| t.nuage[0]), f(|t| t.nuage[1])],
            clair: f(|t| t.clair), ombre: f(|t| t.ombre), orbe: [f(|t| t.orbe[0]), f(|t| t.orbe[1])],
            halo: f(|t| t.halo), devant: f(|t| t.devant), nuit, gris,
        }
    }
    /// Une couleur du plein jour, vue sous cette lumière (face éclairée).
    pub fn c(&self, h: u32) -> Color { let c = hex(h); Color::new(c.r * self.clair.r, c.g * self.clair.g, c.b * self.clair.b, 1.0) }
    /// La même, dans l'ombre.
    pub fn o(&self, h: u32) -> Color { let c = hex(h); Color::new(c.r * self.ombre.r * 0.8, c.g * self.ombre.g * 0.8, c.b * self.ombre.b * 0.86, 1.0) }
    /// La même, réchauffée par une source de lumière proche.
    pub fn pres(&self, k: f32) -> Lumiere {
        let c = hex(0xffdcae);
        Lumiere { clair: mix(self.clair, c, k), ombre: mix(self.ombre, hex(0xd8a898), k), ..*self }
    }
    /// Le plein jour, quel que soit le temps dehors.
    pub fn jour() -> Lumiere { Lumiere { ciel: [WHITE; 5], mer: [WHITE; 3], loin: [WHITE; 3], nuage: [WHITE; 2], clair: WHITE, ombre: hex(JOUR.ombre), orbe: [WHITE; 2], halo: WHITE, devant: BLACK, nuit: 0.0, gris: 0.0 } }
    pub fn teinte(&self, c: u32, k: f32) -> Lumiere { Lumiere { clair: mix(self.clair, hex(c), k), ombre: mix(self.ombre, hex(c), k), ..*self } }
}
