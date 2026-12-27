//! Le petit langage des saynètes (voir assets/scenes.ron).
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub enum Moment { Matin, Jour, Soir, Nuit }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub enum Lieu { Quai, Etabli, Tente, Toile, Feu, Milieu, Ardoise, Pied, Porte, Cable, Maison, Pointe, Galerie,
    /// Là où il a laissé son seau.
    Seau }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub enum Pose {
    Debout, Marche, Trot, Assis, Peche, Dort, Coucou, Rame, Lance, Boit, Nage, Longuevue, Parapluie, Cache,
    /// Sa petite vie.
    Cuisine(Plat), Pompes, Halteres, Corde, Yoga, Lit, Tricote, Balaye, Harmonica, Peigne,
    /// Le peigne ne veut plus sortir de sa moustache : il tire dessus à deux mains.
    PeigneCoince,
    /// Son travail de tous les jours : le registre, la manivelle, regarder la mer.
    Ecrit, Manivelle, Morose, Hache, Etend,
    /// Il aligne ses dominos, un par un, en reculant.
    Aligne,
    /// Il décolle une étiquette.
    Decolle,
    /// Accroupi, les mains vers le sol : il caresse, il puise, il arrange le feu.
    Accroupi,
    /// Les réparations.
    Marteau, Peint, Frotte, Visse, Bricole, Pousse, Tire, Interrupteur, CoupDePied, Lanterne,
    /// Il saute sur un pied, l'autre dans les mains. Le crabe y est encore accroché, ou plus.
    Pince(bool),
    /// Il ajoute un bâton à la craie sur l'ardoise. Il salue, la main à la casquette. Il applaudit. Il joue de la guitare, sur n'importe quoi.
    Craie, Salue, Applaudit, Guitare,
    /// Il porte quelque chose à bout de bras, au-dessus de sa tête. Il tend la main. Il se cache derrière son dos ce qu'il a cassé.
    Souleve, Tend, Cachottier,
    /// Il jette un œil à gauche, un œil à droite : personne ne regarde.
    Louche,
    /// Son humeur, mauvaise en général : il croise les bras, soupire, ronchonne, brandit le poing.
    Croise, Soupire, Colere, Poing, Facepalm, Blase, Doute, Montre, Adosse,
    /// Quand ça va trop loin : il trépigne, il jette sa casquette par terre et saute dessus.
    Trepigne, JetteCap,
    /// « Mouais » : le maximum de sa satisfaction.
    Mouais,
    /// Ce qui lui tombe dessus.
    Surprise, Eternue, Trempe, Carbonise,
    /// Il a mis les doigts dedans : raide, au-dessus du sol, et on lui voit les os. Va avec l'effet Zap.
    Electrise,
    Sonne, Plante, Pique, Vole, Suspendu,
    /// La vraie météo : il s'évente les pieds dans un seau, son parapluie se retourne, il pousse la neige, il la reçoit.
    Evente, Retourne, Pelle, Enneige,
    /// Les bras le long du corps, bien serré : il ne peut plus rien faire.
    Ligote,
    /// Accroché au poteau du linge, à l'horizontale dans le vent. Il creuse. Il compte sur ses doigts. Il regarde le ciel.
    Drapeau, Creuse, Compte, TeteEnLair,
    /// La glace : il dérape, il patine très bien, il tourne sur lui-même, il est pris dedans.
    Derape, Patine, Toupie, Gele,
    /// La langue dehors, puis collée au phare gelé.
    Langue, Colle,
    /// Il se frotte le dos sous la pluie. Il bronze, allongé sur sa serviette.
    Savonne, Bronze,
    /// Allongé sur sa chaise longue, un cornet de glace à la main.
    Transat,
    /// Sa vie de tous les jours : il parle à la foule (une mouette), il compte contre le phare, il dort dans le hamac.
    Discours, CompteMur, Hamac,
    /// Il lit une lettre, il sourit (une seconde), il la range sous sa casquette.
    Lettre, Sourit, SousCasquette,
    /// Il se coupe la moustache, il montre le ciel du doigt, il trempe ses pieds, il souffle sa bougie, il danse, il marche en dormant.
    Ciseaux, Pointe, BainPieds, Souffle, Danse, Somnambule,
    /// À l'établi : il soude, puis il appelle au micro.
    Soude, Appelle,
    /// Le seau : il le lance dans la mer au bout d'une corde, il le vide, il le dispute à quelqu'un.
    Puise, Verse, Tiraille,
    /// Il mange, assis : quatre bouchées et une main sur le ventre (5 s). Le poisson, il le gobe et il en retire l'arête (4,4 s).
    Mange(Plat),
    /// Le sport : il s'étire, il saute bras et jambes écartés, il plie les genoux, il se relève sur le dos. Il n'en peut plus, puis il lève les bras.
    Etire, Ecarts, Flexions, Abdos, Traine, Victoire,
    /// Il s'éponge le front. Assis, les bras sur la tête : il attend que ça tombe.
    Eponge, Protege,
    /// Sur son vélo sans roues.
    Pedale,
    /// Il fait la circulation. Il tombe à plat, bras et jambes écartés.
    Circule, Plat,
    /// Au ping-pong, une poêle à la main.
    Raquette,
}

/// Ce qu'il y a dans la poêle, ou dans sa main.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub enum Plat { Rien, Crepe, Poisson, Tartine, Gateau,
    /// À la cuillère, dans son seau.
    Glace }

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
pub enum Objet {
    /// Un accessoire, tout petit rôle : voir trucs.rs.
    Truc(Truc),
    Croisiere, Tortue, BebeTortue, Canard, Iceberg, Poulpe, Navire, Baleine,
    /// Ce qu'il pêche sans le vouloir : la boîte de conserve, le pneu, le réveil, le caleçon, le panneau « pêche interdite ».
    Conserve, Pneu, Reveil, Calecon, PecheInterdite,
    Barque, Caisse, Valise, Inspecteur, Bouteille, Poisson, Botte, Citrouille, Fantome, Crabe, Casquette,
    Pingouin, Scooter, Pizza, Girafe, Tabouret, Parachute, Aileron, NuagePerso,
    Meteore, Casserole, PhareNeuf, Damier, Linge, Buche, Crepe,
    /// Ce qu'il laisse du poisson.
    Arete,
    /// Le toit du phare, quand quelqu'un l'emporte.
    Toit,
    /// Le cargo qui s'échoue sur l'île. L'effet Echouage le fait monter sur les rochers.
    Cargo,
    /// Le parapluie emporté par le vent, l'œuf et la pierre brûlante, le bonhomme de neige qui se monte tout seul en cinq secondes.
    ParapluieVole, Oeuf, Pierre, Bonhomme,
    /// Un grêlon gros comme lui, une pièce d'or, un tas de terre à côté de son trou, un nuage qui a une moustache.
    Grelon, Piece, Tas, NuageLui,
    /// Pâques : un œuf caché (le numéro choisit son dessin), et le petit seau de plage où le crabe les range tous.
    OeufPaques(u8), Seau,
    /// La Saint-Valentin, Noël, l'automne, l'été, le changement d'heure.
    TableDeux, Traineau, Renne, Feuilles, Chaise, Boule, Pendule,
    /// Le hamac, le chevalet de dos, le tableau de face, le miroir, le phare de sable, le petit tentacule, le gâteau.
    Hamac, Chevalet, Tableau, Miroir, Chateau, PetitTentacule, Gateau,
    /// La radio : sa voix (invisible, sur l'établi), quand elle s'envole, celle de la mouette, le fil de cuivre, la vis en trop.
    Poste, PosteVole, Talkie, Fil, Vis,
    /// L'hiver : la luge, et le rouge-gorge qui habite le toit de la maison.
    Luge, RougeGorge,
    /// Les nouveaux ennuis : l'avion de la poste, la girafe livrée par erreur, le drone, le pivert, la montgolfière, l'autre phare, le nid.
    Avion, Drone, Pivert, Montgolfiere, PhareLoin, Nid,
    /// Le bernard-l'ermite (0 rien sur le dos, 1 le seau, 3 la casquette).
    Bernard(u8),
    /// Les catastrophes : le bouchon de la mer, la caisse de fusées, la tête de la tortue, les dominos, l'huissier, le réalisateur (sa voix), le machiniste, la grue, l'ampoule neuve, le chat géant, la médaille.
    Bouchon, Dominos, Huissier, Realisateur, Machino, Grue, AmpouleNeuve, Medaille,
    /// Les histoires : la gardienne de l'autre phare, le nid au sol (0 l'œuf, 1 avec son bonnet, 2 fêlé, 3 vide), le petit, le chiffon de la mouette.
    Gardienne, NidAuSol(u8), Poussin, Chiffon,
    /// Les visites rares : la sirène, le sous-marin, l'île d'en face.
    Sirene, SousMarin,
    Crabes, Goelands, Bouteilles, TentaculeG, TentaculeD, Soucoupe, Main,
    /// La mouette qui habite l'île. Elle revient toujours sur le toit du tableau, en (271, 167).
    Goeland,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub enum Icone {
    /// « Aïe ! »
    Aie,
    Poisson, Botte, Bateau, Coeur, Zzz, Note, Idee, Exclamation, Question,
    Cafe, Planche, Pinceau, Soleil, Etoile, Brique, Eponge, Phare, Pizza, UneEtoile, Colere, Points, Larme, Telephone, Radio,
    /// Son pourboire.
    Sous,
    /// « Coupez ! »
    Clap,
    /// Des gros mots de bande dessinée.
    Juron,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub enum Effet {
    /// Un effet qui ne sert qu'à une scène : voir greffes.rs.
    Gag(Gag),
    Tempete, FeuArtifice, PhareClignote,
    /// Arrête la pluie.
    Eclaircie,
    /// Nuage de bricolage autour du héros.
    Poussiere,
    /// Rayon tracteur sous la soucoupe.
    Rayon,
    /// Une énorme vague traverse l'écran (4 s).
    Vague,
    /// Les passagers du paquebot prennent des photos.
    Photos,
    Disco,
    /// La mer se vide comme une baignoire, puis se remplit (24 s).
    Vidange,
    /// Le phare décolle, puis revient en parachute (8,5 s).
    Decollage,
    /// Éclair sur le héros.
    Zap,
    /// Éclair sur le phare.
    Foudre,
    /// Grand nuage de travaux autour du phare.
    Chantier,
    /// Le phare se lève sur ses deux jambes, prend sa valise et s'en va par la mer.
    Depart,
    /// Toute l'image tremble.
    Secousse,
    /// Le cargo percute l'île : tremblement, rochers qui sautent, conteneurs qui volent. Le dernier touche le phare après 1,15 s.
    Echouage,
    /// La neige du toit du phare lui tombe dessus.
    Avalanche,
    /// Dans la brume, l'ardoise et la mouette ont l'air de quelqu'un.
    Silhouette,
    /// Le clou de trop, planté dans le phare. Chaque Fissure lancée ensuite monte plus haut que la précédente.
    Clou, Fissure,
    /// Le phare vacille sous le dos du gardien : un peu, puis beaucoup.
    Vacille,
    /// La barque est restée attachée au phare : plus elle s'éloigne, plus il penche.
    Corde,
    /// L'inspecteur donne un grand coup de tampon, sur le phare ou sur le gardien, selon où il regarde (0,8 s).
    Tampon,
    /// Le soleil s'éteint avec la lampe, se balance, tombe sur le phare (3,1 s) et rebondit dans la mer (5,1 s).
    Extinction,
    /// L'île neuve pointe son canon, allume la mèche et tire (1,3 s). Le boulet arrive à 2,4 s : sur le phare, puis sur le gardien.
    Canon,
    /// La casserole sur sa tête : les grêlons y rebondissent.
    Casque,
    /// Son seau sur la tête, à la place du chapeau.
    SeauEnTete,
    /// La lavande arrosée refleurit, puis quelque chose tombe dessus. Cela reste jusqu'au fondu.
    Fleurit, Aplatit,
    /// L'arc-en-ciel, posé au pied du phare.
    ArcEnCiel,
    /// L'île gelée brille.
    Verglas,
    /// Un éclair au loin, tout de suite.
    Tonnerre,
    Etoiles,
    /// Il est couvert de savon.
    Mousse,
    /// Il cuit doucement.
    CoupDeSoleil,
    /// Il pleut sous le nuage à moustache, et seulement là.
    Averse,
    /// Cinq, quatre, trois, deux, un : une seconde chacun, en lumières dans le ciel. L'année suit, avec Annee.
    Rebours, Annee,
    /// Les papillons viennent voir. Puis il éternue, et toutes les fleurs s'en vont.
    Papillons, Petales,
    /// Le tas de feuilles explose.
    Envol,
    /// Ses lunettes de soleil.
    Lunettes,
    /// Le bouquet final, bien trop près du phare.
    Bouquet,
    /// Le hamac fait un tour complet.
    Tonneau,
    /// Un poisson dans les étoiles (9 s).
    Constellation,
    /// La bougie est soufflée.
    Soufflee,
    /// La radio saute.
    PosteSaute,
    /// L'hiver : une aurore dans le ciel, et son pantalon trop près du feu.
    Aurore, Roussi,
    /// La girafe tend le cou. Les insectes arrivent. Tout le paquebot prend la même photo. Les deux phares se provoquent.
    Cou, Insectes, Flash, Duel,
    /// La mer se vide pour de bon. Toutes les fusées partent du phare. L'île s'en va à la nage.
    Bouchon, Fusees, Nage,
    /// Les dominos tombent (le dernier touche le phare après 2,4 s, sans aucun effet), et le pin se couche sur la tente (0,75 s).
    Domino, PinTombe,
    /// Tout est saisi. L'équipe du film est là. La boule de la grue recule, puis touche le phare (2,9 s). Le chat pousse, trois fois. La médaille est accrochée au clou.
    Saisie, Tournage, Boulet, Chat, Medaille,
    /// La sirène est sortie de l'eau. Le sous-marin sort son périscope, puis le reste (4,4 s).
    Sirene, Periscope,
    /// Il vient essuyer l'écran, de l'autre côté (14 s).
    Vitre,
    /// Pendant qu'il dort, la mouette lui picote le nez, puis lui tire la moustache (5,2 s). Ou bien elle se soulage sur lui (2,2 s).
    Picote, Cadeau,
    /// Le crabe : le pied sort de la couverture, la pince serre, et l'orteil est bandé.
    Orteil, Pince, Pansement,
    /// Il arrache une étiquette de l'huissier (1,9 s), ou la dernière, qui est élastique (3,6 s).
    Arrache,
}

/// Les accessoires. Chacun se pose sur l'île, se tient dans une main, dans un bec ou sur une tête.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
pub enum Truc {
    Crayon, Manivelle, HacheCoincee, Beret, Etoile, Haltere, Marguerite, Parapluie, Savon, Tonneau, Chaussette, PantalonGele,
    Chaise, Serviette, Pancarte(u8), Billet, Notice, Enveloppe, Facture, Constat, Mouchoir, Tasse, Cocktail, Soupe,
    ToitMoulin, PetitColis, PansementGeant, Pain, Carotte, Tartine, Assiette, GlaconPoisson, LigneGelee,
    TenteVole, TenteRoulee, CordeLinge, PieceRadio, Pieces, Talkie, Botte, Poisson, Casquette, CasquetteRouge, Couronne,
    Allumette, Bouton, Clou, Marteau, Morceau(u8), Lunettes, Tampon, Bouteille, Lettre, Ampoule, Ventouse, Chapeau, Colis, Peigne,
    Journal, Page, Crabe, Bouee, Barquette, PeignePlante, ArcEnCiel, Plume, Vitre, Oeuf, Sac, Projecteur, Notes, Guimauve, Chrono, Cornet, Confiture, Crepe, Periscope, PetiteTortue,
    /// Un passager du paquebot, son cocktail à la main.
    Passager,
    /// Une part de pizza. Un chiffon.
    PartPizza, Chiffon,
    /// Le toit du phare, sur sa tête.
    ToitPhare,
    /// Un petit gâteau, une seule bougie.
    PetitGateau,
    /// Son chapeau de paille, enfin celui d'un touriste. Le touriste, en caleçon. Un caneton dans sa casquette.
    /// Son assiette ébréchée, et la belle.
    Ebrechee, Porcelaine,
    Poele, ChapeauPaille, Touriste, CasquetteCaneton,
    /// Il remonte sur le dos, tout cuit.
    PoissonCuit,
}

/// Ce que quelqu'un porte. Ce qu'on tient se range à la fin de la scène ; le reste dure jusqu'au fondu.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub enum Habit {
    /// Dans sa main de devant, dans l'autre, ou sur sa tête.
    Main(Truc), Autre(Truc), Tete(Truc),
    /// La mouette : dans son bec, sur sa tête, à sa patte.
    Bec(Truc), Chapeau(Truc), Patte(Truc),
    /// La mouette tient en l'air sur quelque chose, sans voler.
    Posee,
    /// Lui : une rayure de peinture dans le dos, puis tout le reste. De l'encre sur le ciré, une figure bleue, sept couleurs, la marque blanche d'une mouette. Son cadeau sur la figure. Des algues sur la casquette.
    Fiente, Algues,
    Raye, Rouge, Tache, Bleu, SeptCouleurs, Silhouette,
    /// Sa moustache : en ressort, gelée, hérissée, allumée, à l'horizontale.
    Ressort, Gelee, Herissee, Allumee, Couchee,
    /// Le pouce énorme. Un pied nu. Deux glaçons aux pieds. Le pied en feu. Sans son manteau. Son pull à trois manches. Dans un tonneau.
    Pouce, PiedNu, Glacons, PiedEnFeu, SansManteau, Pull, Tonneau,
    /// Tout le métal de l'île est collé sur lui. L'ampoule s'allume dans sa bouche.
    Aimant, AmpouleBouche,
    /// La mouette, elle aussi, peut avoir une moustache, être un bonhomme de neige, être scotchée.
    MouetteMoustache, MouetteNeige, MouetteScotch, MouetteRouge, UnePatte,
    /// Sa tenue de sport. La chemise à fleurs et les palmes d'un touriste.
    Sport, Fleurs, Palmes,
}
impl Habit {
    /// Ce qu'on a en main ou au bec ne survit pas à la scène.
    pub fn passe(self) -> bool { matches!(self, Habit::Main(_) | Habit::Autre(_) | Habit::Bec(_) | Habit::Patte(_) | Habit::Posee | Habit::Ressort | Habit::Couchee | Habit::Tonneau | Habit::PiedEnFeu | Habit::AmpouleBouche | Habit::Aimant | Habit::Glacons | Habit::UnePatte | Habit::Fiente | Habit::Algues | Habit::PiedNu | Habit::Sport | Habit::Fleurs | Habit::Palmes) }
}

/// Les effets d'une seule scène, dessinés dans greffes.rs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub enum Gag {
    /// Le registre en gros plan : trois jours, trois fois rien. Avec la patte de la mouette pour signature.
    Page, Signature,
    /// Il se voit dans la vitre toute propre. L'équipage sort sur le pont.
    Reflet, Equipage,
    /// La peinture fraîche sur le mur, et des pas rouges partout.
    Fraiche, Pattes,
    /// Un grand jet d'eau sort de la bûche.
    Jet,
    /// La toile se gonfle quand il ronfle. Le phare brille comme neuf. Le seau déborde. Une petite brise.
    TenteGonfle, Brille, SeauDeborde, Brise,
    /// Le journal : tranquille, à l'envers avec le crabe, tourné dans tous les sens, ou sans sa page des sports.
    Journal, AEnvers, Travers, PageArrachee, Becs, Choc,
    /// Les dames : la partie, les pions avalés, emportés, sous la neige.
    Partie, Gobe, PionsVent, PionsNeige,
    /// La vitre fendue par une note trop haute, les poissons qui fuient, la mouette partie comme une fusée, la queue de la baleine.
    VitreFendue, PoissonsFuient, Trainee, CoupQueue,
    /// Il pleut sous le parapluie. La peinture coule. Le hamac plein d'eau, ou sous la neige. La lessive sur la corde.
    PluieDessous, Coule, HamacPlein, HamacNeige, LessiveSurPlace,
    /// Le vrai phare penche, ou prend l'eau. La lampe en grand. Une ombre dans la brume. La longue-vue se vide. La corde attrape la mouette.
    Penche, PrendLEau, PleinFeu, Geant, VideLunette, Cordage,
    /// Le périscope sous la tente, dans son dos. Il fait non.
    Guet, Non,
    /// 1, 2, 3, soleil : il compte, il se retourne, ils se figent, et la mouette perd l'équilibre.
    Compte, Stop, Fige, Perd,
    /// La radio : la foudre sur l'antenne, l'antenne qui tourne au vent, la radio qui enfle, les essuie-glaces et le bras vert de la soucoupe, le piment à lunettes noires, le pain des passagers, un paquebot dans la brume.
    FoudreAntenne, Girouette, PosteGonfle, EssuieGlaces, BrasVert, Piment, PainsLances, OmbreBateau,
    /// L'encre coule sur la lettre. Le petit fait tout comme lui.
    LettreEncre, PoussinCopie,
    /// Le bonhomme de neige croise les bras, puis il a une plus grosse carotte. Le seau de grêlons, et la confiture. L'eau qui bout. L'étoile qui rit. Le nuage-mouette. La brume qui se lève.
    BonhommeCroise, GrosNez, SeauGrele, Nappage, SeauBout, EtoileRit, NuageMouette, Trouee,
    /// Le renne tire la tente. Le bateau s'échoue dans son dos. L'étiquette sort du feu.
    Attelage, Echoue, EtiquetteFeu,
    /// Les pannes : le cadeau de la mouette, du haut du toit, sur la lampe ou sur lui. La corne de brume, et le mur de tôle.
    Besoin, BesoinLui, Corne, Tole,
    /// La montgolfière ne contrôle plus rien, puis elle est coincée. Le vent la reprend. Le toit est tordu. Il recrache la mer. La mouette a mordu les étoiles.
    Folle, Coincee, Rafale, ToitTordu, Recrache, Mord,
    /// Le crabe clignote, puis il rend le bout de câble. La pluie du petit nuage. Le toit fait le tour de l'horizon. La baleine a le nez rouge, et son éternuement gèle.
    CrabePhare, BoutCable, PluiePerso, ToitHorizon, Enrhume, EternueGele,
    /// La pieuvre crache sur son ciré, ou sur la lampe. Les goélands arrachent le toit, et l'emportent, ou le laissent retomber.
    CracheHaut, CrachePhare, Rapt, RaptRate,
    /// Le parachute sur toute l'île. Les canetons. Le bras de fer. La photo de la mouette. Le papillon sur son nez. Les deux phares se répondent. Sa moustache dans le ciel.
    VoileGeante, Canetons, BrasDeFer, MouettePhoto, PapillonNez, PhareCoule, MoustacheCiel,
    /// Les réparations : le phare tourne, il éternue des étincelles, sa moustache s'ouvre en parapluie, tout s'éteint sauf la lampe, il frotte avec sa moustache.
    Tourne, Etincelles, BrosseParapluie, NoirPartout, FrotteMoustache,
    /// Trop de scotch. Le manteau cloué au toit. Le parapluie brûle sur l'ampoule, ou soulève le phare. On frappe derrière les planches. Il a poussé trop fort.
    ScotchEtire, BouleScotch, ManteauCloue, ParapluieBrule, Souleve, Frappe, PencheTrop,
    /// Les catastrophes : la lueur, le choc, la mer qui bout. Les feux de recul, le bras à la fenêtre. Le bouton défendu, l'explosion au loin. Le souffle, vers la droite ou vers la gauche. Le fil qui pend, puis la mèche qui fait le tour du phare. La fuite.
    Lueur, Impact, Bouillon, FeuxDeRecul, Invite, BoutonRouge, AuLoin, SouffleD, SouffleG, Fil, Meche, Fuite,
    /// Quand tout finit bien.
    FeuFinal,
    /// Les scènes rares : la fêlure de notre écran. L'île jumelle arrive, puis repart ; la grimace, les casquettes échangées. La girafe dans sa caisse. La montagne de bouteilles, la lettre retournée, puis tout s'écroule.
    Fele, Cousine, CousinePart, Grimace, Echange, GirafeCaisse, Montagne, Retournee, Avalanche2,
    /// La pichenette. Le phare passe tout près de nous, revient chercher la mouette, rejoint la file. La boule de verre.
    Pichenette, Passage, Bras, File, Boule,
    /// Le robinet se rouvre. L'île se lève et s'en va. On démonte tout le décor. Le chat chasse la lumière.
    Robinet, Tortue, Demonte, Chat,
    /// Le crabe ne veut pas être balayé. Le pingouin redresse le phare avec son cric.
    Balai, Cric,
    /// Le sport : la mouette et le crabe courent à sa place.
    Relais,
    /// La corde à sauter se déroule, et lui avec. Les pompes, avec du monde sur le dos. Le bain de pieds : on le chatouille, puis on lui fait un câlin. La sirène plonge.
    Deroule, Poids, Chatouille, Calin, Plonge,
    /// Les fins heureuses : le faisceau trouve le bateau, le jour sans accident sur l'ardoise, la pomme de pin, les invités et leurs brochettes.
    Naufrage, JourSans, PommeDePin, Grillades,
    /// L'essuie-glace : vissé, au travail, emballé, la crasse sur la figure, la mouette au bout. Le carton : plié, glissé, trop épais. Le vélo : posé, pédalé, pédalé par la mouette.
    EssuiePose, Balaie, Emballe, Crasse, Balade, Pliage, Cale, CaleTrop, Velo, Pedale, VeloMouette,
    /// La balance, les copines dessus, la crêpe partagée. Le galet qui part et qui revient, le ping-pong du poisson. Le cerf-volant, la rafale, le fil autour du phare.
    Balance, Volee, Partage, Galet, GaletRetour, PingPong, CerfVolant, Tourbillon, Enroule,
    /// La vaisselle à laver, la vague qui échange l'assiette, ce qu'il jette, ce que le poulpe rapporte, et son pourboire. La guimauve, collée à la moustache, puis partout.
    Pile, VagueAssiette, Jette, Rapporte, Pourboire, Guimauve, Collee, Eclate,
    /// La purée de pois, la chaise qu'il trouve à tâtons, le pont du cargo, la main tendue, et le brouillard qui s'en va.
    Puree, Tatonne, Pont, Poignee, Eclaircie,
    /// La file de canetons, le dernier rendu à sa mère, ou toute la couvée derrière lui. La valise ouverte, et celles qu'il y a dedans. Le concours des dauphins, et leur note.
    Canards, CanetonRendu, Couvee, ValiseOuverte, Gigogne, Dauphins, Zeros,
}
impl Gag {
    /// Ces effets-là restent en place d'une scène à l'autre, jusqu'à la fin de leur durée.
    pub fn reste(self) -> bool { matches!(self, Gag::Fraiche | Gag::Pattes | Gag::VitreFendue | Gag::BouleScotch | Gag::ManteauCloue | Gag::Fele | Gag::EssuiePose | Gag::Cale | Gag::CaleTrop) }
}

/// Ce que l'île garde quelques histoires, après coup.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub enum Trace { Epave, Girafe, Botte, Bernard, Boulet, Etiquettes, Fusee, Domino, Medaille, Fauteuil, Bouteilles,
    /// Le cadeau tombé du traîneau. Il attend le jour de Noël au pied du sapin.
    Cadeau }

/// Ce qu'on peut toucher du doigt, en plus du gardien, du phare, de la mouette et de la mer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Touche { Feu, Pin, Tente, Maison, Astre, Ciel }
impl Touche {
    /// Pour dire à la page ce qui a été touché.
    pub fn nom(self) -> &'static str { match self { Touche::Feu => "feu", Touche::Pin => "pin", Touche::Tente => "tente", Touche::Maison => "maison", Touche::Astre => "astre", Touche::Ciel => "ciel" } }
    pub fn duree(self) -> f32 { match self { Touche::Feu => 1.3, Touche::Pin => 1.8, Touche::Tente => 1.8, Touche::Maison => 2.2, Touche::Astre => 2.0, Touche::Ciel => 2.6 } }
}

/// Ce qui peut lâcher, de la simple ampoule au phare en tas.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub enum Panne { Ampoule, Vitres, Courant, Toit, Trou, Penche, Casse, Ecroule,
    /// Il bascule d'un bloc, à gauche sur le camp ou à droite sur la maison. Il touche le sol après une seconde.
    TombeG, TombeD,
    /// Un boulet de canon. Il n'en reste que la lanterne, qui retombe dans le trou.
    Explose,
    /// Il était gonflable, il était en carton, il est saisi : il n'y a plus de phare du tout.
    Degonfle, Carton, Saisi,
}
impl Panne {
    pub fn tombe(self) -> bool { matches!(self, Panne::TombeG | Panne::TombeD) }
    /// Il est parti d'un seul morceau.
    pub fn envole(self) -> bool { matches!(self, Panne::Degonfle | Panne::Carton | Panne::Saisi) }
}

/// Ce qu'il peut porter dans les bras en marchant.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub enum Charge { Bois, Seau, Linge, Poisson, Damier, Lanterne, Bouchon, Ampoule }

/// Ce qui recouvre les vitres.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub enum Salete { Fiente, Pizza, Encre, Poisson, Algues, Insectes }

/// La place d'une carte dans la scénette.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub enum Role {
    /// L'arrivée en barque, une seule fois.
    Ouverture,
    /// Son travail de gardien : monotone. Le phare marche.
    Travail,
    /// Sa petite vie, à temps perdu. Le phare marche.
    Vie,
    /// Une petite panne, réparable.
    Panne,
    /// Il répare. Le champ `repare` dit quoi.
    Reparation,
    /// La grosse catastrophe finale, et sa chute, juste avant le fondu. Rien n'est réparé.
    Chute,
    /// Une histoire sur trois finit bien : le phare tient, et le soir tombe.
    Fin,
    /// Réaction à un clic.
    Clic,
}

/// Les rayons du menu, dans l'ordre du document des scripts. La page les connaît par leur rang.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
pub enum Rayon { Travail, #[default] Quotidien, Loisirs, Mouette, Evenements, Etabli, Histoires, VraieMeteo, Fetes, Saisons, Rares, Animaux, Pannes, Reparations, Catastrophes, Heureuses, Doigt }

/// Ce qui fait rire dans une scène. Jamais deux fois le même effet dans une histoire.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub enum Sorte {
    /// Ce qu'il lance lui revient dessus. Une décharge. Quelque chose passe dans son dos. Quelqu'un le copie.
    Retour, Decharge, Dos, Copie,
    /// Il finit à l'eau. Il finit la tête dans le sable. Quelqu'un lui prend quelque chose. Quelque chose s'envole.
    Eau, Sable, Vol, Envole,
    /// Il finit tout noir. La mouette le note, ou lui présente la facture. Quelque chose lui tombe dessus.
    Noir, Note, Chute,
}

/// Un événement qui vient, de temps en temps, se greffer sur une scène ordinaire.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Greffe {
    /// Seulement par ce temps-là, observé pour de vrai, et jamais pendant une vigilance.
    #[serde(default)]
    pub si: Option<Ciel>,
    #[serde(default)]
    pub sorte: Option<Sorte>,
    pub fait: Vec<Etape>,
}

/// Le temps qui rend une carte plus probable.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub enum Ciel { Orage, Vent, Neige, Brume,
    /// Assez de neige par terre pour la pelleter.
    NeigeAuSol,
    PluieEtVent,
    /// 30 °C ou plus dehors.
    Chaud,
    Pluie, Grele,
    /// Le ciel dégagé, le jour comme la nuit.
    Beau,
    /// Gris, mais sec.
    Couvert,
    /// Il vient de pleuvoir, et le soleil revient.
    Eclaircie,
    /// 0 °C ou moins dehors.
    Gel,
}

/// Les jours de fête, avec leur décor. Pâques et le changement d'heure bougent chaque année : voir temps.rs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub enum Fete { NouvelAn, Chandeleur, SaintValentin, PremierAvril, Paques, Musique, QuatorzeJuillet, Halloween, Noel, ChangementHeure }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub enum Saison { Printemps, Ete, Automne, Hiver }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub enum Decor { Tente, Feu, Maison }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub enum Cote { Gauche, Droite }

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub enum Etape {
    /// Le héros marche jusqu'à un lieu (il prend l'escalier du phare s'il le faut).
    Marcher(Lieu),
    /// Il marche jusqu'à un lieu en poussant la neige : le sol reste dégagé derrière lui.
    Deneiger(Lieu),
    /// La neige recouvre ce qu'il a dégagé.
    Reneiger,
    /// La même chose, au trot.
    Trotter(Lieu),
    /// Prend une pose pendant N secondes. La pose est gardée jusqu'à la suivante.
    Pose(Pose, f32),
    /// Bulle de pensée pendant N secondes.
    Penser(Icone, f32),
    /// La même bulle, au-dessus d'un objet.
    Parler(Objet, Icone, f32),
    Attendre(f32),
    Regarder(Cote),
    /// Fait apparaître un objet en (x, y). L'écran fait 480 x 270, (0, 0) en haut à gauche.
    Montrer(Objet, f32, f32),
    /// Lance le déplacement d'un objet vers (x, y) à N pixels/seconde, sans attendre.
    Aller(Objet, f32, f32, f32),
    /// Attend que l'objet soit arrivé.
    Rejoindre(Objet),
    Cacher(Objet),
    /// Le premier objet est suspendu sous le second.
    Accrocher(Objet, Objet),
    Decrocher(Objet),
    /// Place directement le héros en (x, y).
    Placer(f32, f32, Pose),
    /// Déplace le héros en ligne droite jusqu'à (x, y), et attend l'arrivée.
    Glisser(f32, f32, f32, Pose),
    Plouf(f32, f32),
    /// Le héros suit un objet, avec un décalage (dx, dy), jusqu'à Lacher, Placer ou Glisser.
    Suivre(Objet, f32, f32),
    Lacher,
    /// Il rapporte son seau à sa place, s'il n'y est pas. Quelqu'un le renverse.
    RangerSeau,
    RenverserSeau,
    Enlever(Decor),
    Remettre(Decor),
    /// De temps en temps, un de ces événements prend la place de la suite normale.
    Evenement(Vec<Greffe>, Vec<Etape>),
    /// Il porte quelque chose de drôle, ou la mouette. Il le garde jusqu'à la fin de l'histoire, sauf Oter.
    Habiller(Habit), Oter(Habit),
    /// Il note la panne sur l'ardoise, à sa manière (voir ardoise.rs). Une bûche de plus sur le tas, ou une de moins.
    Noter(u32), Bois(i8),
    /// Joue une seule des suites proposées, tirée au sort.
    Hasard(Vec<Vec<Etape>>),
    Repeter(u32, Vec<Etape>),
    /// Lance un effet pendant N secondes, sans attendre.
    Effet(Effet, f32),
    /// Le phare tombe en panne. Il s'éteint.
    Casser(Panne),
    /// Les vitres sont couvertes de quelque chose. C'est aussi une panne.
    Salir(Salete),
    /// La panne en cours est réparée, avec un rafistolage visible. Le numéro choisit la variante, 0 au hasard.
    Reparer(u8),
    /// L'interrupteur.
    Eteindre,
    Allumer,
    /// L'horloge s'affole : il est N heures de plus qu'en vrai, et le ciel suit. 24 revient à l'heure juste.
    Heure(f32),
    /// Le soir tombe, en quelques secondes, sans attendre. Rien ne change s'il fait déjà nuit.
    Soir,
    /// Le phare suit la main géante.
    Emporter,
    Reposer,
    /// Le phare se retrouve la tête en bas.
    Retourner,
    /// Il prend quelque chose dans les bras, ou le pose.
    Porter(Charge),
    Poser,
    /// La mouette reste sur sa tête, où qu'il aille, jusqu'à Envoler.
    Percher,
    Envoler,
    /// Il offre l'écharpe à la mouette. Elle la garde jusqu'au fondu.
    Echarpe,
    /// Il se rate la moustache. Elle reste de travers jusqu'au fondu.
    Raser,
    /// Une pièce de plus à la radio. Ou plus de radio du tout.
    Piece, Demonter,
    /// L'île gardera cette trace pendant quelques scénettes.
    Laisser(Trace),
    /// Elle n'est plus là.
    Oublier(Trace),
    /// L'étiquette qu'il tenait est maintenant sur la mouette. Elle la garde jusqu'au fondu.
    Coller,
    /// La mouette est plus contente de lui, ou moins.
    Humeur(i8),
    /// Il montre son agacement, d'une façon tirée au sort.
    Raler,
    /// Une partie de pêche, tirée au sort : deux à cinq prises, des poissons pour le seau, et le reste qu'il rejette.
    /// `autres` : ce qui mord, combien de temps ça résiste, et sa réaction. `encore` : quand la même chose mord une deuxième fois.
    /// `fins` : (chances, la suite) quand il a pris du poisson. `bredouille` : quand il n'en a pas pris.
    Peche { autres: Vec<(Objet, f32, Vec<Etape>)>, encore: Vec<Etape>, fins: Vec<(u32, Vec<Etape>)>, bredouille: Vec<Etape> },
    /// À la fin d'une partie de pêche : autant de fois qu'il a de poissons, N au plus.
    ParPoisson(u32, Vec<Etape>),
    /// Le poisson tombe dans le seau. La mouette en avale un. Il en suspend un à sécher, sous la toile de l'abri. Tout passe à la poêle.
    AuSeau, Avaler, Suspendre, Frire,
}

fn un() -> u32 { 1 }

#[derive(Clone, Debug, Deserialize)]
pub struct Scene {
    pub nom: String,
    /// Nom affiché dans le menu. Vide = absente du menu.
    #[serde(default)]
    pub titre: String,
    /// Sa place dans le menu, la même que dans le document des scripts.
    #[serde(default)]
    pub rayon: Rayon,
    /// Son numéro dans le document des scripts. 0 : elle n'y est pas.
    #[serde(default)]
    pub numero: u16,
    /// Chances relatives d'être tirée.
    #[serde(default = "un")]
    pub poids: u32,
    /// Vide = à toute heure.
    #[serde(default)]
    pub moments: Vec<Moment>,
    /// Seulement pendant cette fête. Choisie au menu, elle apporte sa date et son décor.
    #[serde(default)]
    pub fete: Option<Fete>,
    /// Seulement ce jour-là : (mois, jour).
    #[serde(default)]
    pub jour: Option<(u32, u32)>,
    /// Seulement pendant cette saison.
    #[serde(default)]
    pub saison: Option<Saison>,
    /// Les moments où elle revient plus souvent : le café le matin, le lit la nuit.
    #[serde(default)]
    pub prefere: Vec<Moment>,
    /// Seulement quand la radio en est là, de 0 à 4.
    #[serde(default)]
    pub radio: Option<u8>,
    /// Some(true) : seulement sous la pluie. Some(false) : seulement au sec.
    #[serde(default)]
    pub pluie: Option<bool>,
    /// Jamais dans le gel ni la neige : il n'y a ni lavande à arroser, ni papillons. Choisie au menu, elle les enlève.
    #[serde(default)]
    pub doux: bool,
    /// Quatre fois plus de chances par ce temps-là. Elle reste possible par les autres.
    #[serde(default)]
    pub aime: Option<Ciel>,
    /// Seulement par ce temps-là, observé pour de vrai. Choisie au menu, elle l'apporte avec elle.
    #[serde(default)]
    pub seulement: Option<Ciel>,
    /// Vrai : elle se tait pendant une vigilance orange ou rouge.
    #[serde(default)]
    pub prudente: bool,
    /// Un chapitre d'une grande histoire : (histoire, chapitre). Tous se jouent dans l'ordre, pendant la même partie.
    #[serde(default)]
    pub histoire: Option<(u8, u8)>,
    /// Une scène rare : une histoire sur quinze en contient une.
    #[serde(default)]
    pub rare: bool,
    /// Seulement quand la mouette est contente (1) ou vexée (-1).
    #[serde(default)]
    pub humeur: Option<i8>,
    /// Seulement quand il reste tant d'étiquettes de l'huissier. Elle ouvre alors la scénette.
    #[serde(default)]
    pub etiquettes: Option<u8>,
    /// Ce qui fait rire dans cette scène, pour ne pas rejouer deux fois le même effet.
    #[serde(default)]
    pub sorte: Vec<Sorte>,
    pub role: Role,
    /// Pour une réparation : la panne qu'elle répare.
    #[serde(default)]
    pub repare: Option<Panne>,
    pub etapes: Vec<Etape>,
}

/// À peu près combien de secondes dure une suite d'étapes, sans événement.
fn secondes(v: &[Etape]) -> f32 {
    v.iter().map(|e| match e {
        Etape::Pose(_, s) | Etape::Attendre(s) => *s,
        Etape::Penser(_, s) | Etape::Parler(_, _, s) => s.max(1.3),
        Etape::Marcher(_) | Etape::Trotter(_) => 1.5,
        Etape::Glisser(..) | Etape::Rejoindre(_) => 0.8,
        Etape::Soir => 7.0,
        Etape::Evenement(_, w) => secondes(w),
        Etape::Hasard(w) => w.iter().map(|x| secondes(x)).sum::<f32>() / w.len().max(1) as f32,
        Etape::Repeter(n, w) => *n as f32 * secondes(w),
        _ => 0.0,
    }).sum()
}
impl Scene {
    /// Trop longue pour une histoire d'une minute à peine.
    pub fn traine(&self) -> bool { matches!(self.role, Role::Vie | Role::Travail) && secondes(&self.etapes) > 18.0 }
    /// Les événements qui peuvent se greffer sur elle.
    pub fn greffes(&self) -> Vec<&Greffe> {
        fn chercher<'a>(l: &'a [Etape], v: &mut Vec<&'a Greffe>) {
            for e in l { match e { Etape::Evenement(g, n) => { v.extend(g); chercher(n, v); } Etape::Repeter(_, n) => chercher(n, v), Etape::Hasard(h) => h.iter().for_each(|n| chercher(n, v)), _ => {} } }
        }
        let mut v = vec![]; chercher(&self.etapes, &mut v); v
    }
    /// Ce que cette carte casse, si elle casse quelque chose.
    pub fn casse(&self) -> Option<Panne> {
        fn chercher(l: &[Etape]) -> Option<Panne> {
            l.iter().find_map(|e| match e { Etape::Casser(p) => Some(*p), Etape::Salir(_) => Some(Panne::Vitres), Etape::Hasard(v) => v.iter().find_map(|l| chercher(l)), Etape::Repeter(_, v) | Etape::Evenement(_, v) => chercher(v), _ => None })
        }
        chercher(&self.etapes)
    }
}

pub fn lire(texte: &str) -> Result<Vec<Scene>, String> {
    let v: Vec<Scene> = ron::from_str(texte).map_err(|e| e.to_string())?;
    if v.is_empty() { return Err("aucune saynète".into()); }
    Ok(v)
}

pub const INTEGREES: &str = include_str!("../assets/scenes.ron");
