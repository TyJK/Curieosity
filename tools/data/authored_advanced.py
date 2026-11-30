"""
Curieosity's advanced materials, in the vessels that weigh what goes in (WEIGHED in
gen_authored.py, ProcessType::weighs in the game). A recipe there is its ingredients and the ratio
between them, and that is the lesson of these materials:

  alloys and high-entropy alloys (Arc Melter): cobalt, chromium, iron and nickel melted with a
      quarter part of aluminium make a soft face-centred cubic alloy; with a whole part, a hard
      body-centred cubic one
  frameworks (Solvothermal Reactor): four zinc to three terephthalate build MOF-5's corner; one
      to one builds MOF-2's paddlewheel sheets instead
  superconductors (Tube Furnace, then the Cryostat): Bi-2212 and Bi-2223 are the same four oxides
      at two ratios, one copper-oxide layer apart and 25 degrees apart in where they superconduct
  energy materials (Tube Furnace, Glovebox): NMC 111 and NMC 811 are one cathode's dial, nickel
      against cobalt; caesium and lead bromide make three different crystals at three ratios
  nanomaterials, 2D and ceramics (Tube Furnace, Glovebox): Ti3AlC2 against Ti2AlC, the layer count
      is the ratio; quantum dots, whose size is their colour

Arc-melted alloys are written atom for atom (Invar's 36% nickel is 16 iron to 9 nickel). Each
framework's equation is its formula unit, with the acid the linkers give up; the solvent is the
vessel's, not an ingredient, except where water is built into the framework. Ceramics are written
from the carbonates and oxides that are weighed out, with the carbon dioxide they give off.

Imported from authored_content.py after the multi-step processes and before the locked previews.
"""

from authored_content import X, E6, E7, MILESTONES
from gen_authored import Milestone, R, ARCMELT, SOLVO, TUBE, GLOVE, FLASK, PRESS, MIX, HEAT, CRYO, CVD


def N(key, name, formula, desc, wiki, color=None, props=(), smiles=None, balance=None):
    """A new solid with its own description and article."""
    X(key, name, formula, "Solid", desc, wiki, id=0, color=color, smiles=smiles, props=props, balance=balance)


def PC(name):
    """PubChem's record for a compound with no Wikipedia article of its own."""
    from urllib.parse import quote
    return "https://pubchem.ncbi.nlm.nih.gov/compound/" + quote(name, safe="")


HEA = "High-entropy_alloy"
GLASS = "Amorphous_metal"
MOF = "Metal–organic_framework"
CARBOX = "Carboxylate-based_metal–organic_frameworks"
RETIC = "Reticular_Materials"
METAL = ("IsMetal",)

# --------------------------------------------------------------------------------------------------
# The two vessels open the families (their unlock lines are VESSEL_SPECS' in src/data/common.rs)
# --------------------------------------------------------------------------------------------------
MILESTONES += [
    Milestone("ZSM5", unlock=(SOLVO,),
              message="Zeolites grow in sealed, heated water. Chemists took the trick to metal ions and organic "
                      "linkers: the Solvothermal Reactor is unlocked, and in it the proportions are the recipe."),
    # and one for the frameworks: it also breaks up a long stretch of the Modern era's steps
    Milestone("MOF5", message="Kitagawa, Robson and Yaghi share the 2025 Nobel Prize in Chemistry for metal-organic "
                              "frameworks: crystals with more inside than outside, built to order."),
    Milestone("NdFeB", unlock=(ARCMELT,),
              message="Sagawa's magnet is two neodymium, fourteen iron and one boron, and nothing else will do. "
                      "The Arc Melter is unlocked: in it, the proportions are the recipe."),
]

# --------------------------------------------------------------------------------------------------
# Alloys and high-entropy alloys (Arc Melter)
# --------------------------------------------------------------------------------------------------
N("CoCrFeNi", "CoCrFeNi Alloy", "CoCrFeNi",
  "Cobalt, chromium, iron and nickel in equal parts: four metals that settle into one face-centred cubic "
  "crystal, soft and tough. The parent of the aluminium series.", HEA, color="#a9adb3", props=METAL)
N("Al025HEA", "Al0.25CoCrFeNi", "AlCo4Cr4Fe4Ni4",
  "A quarter part of aluminium added to CoCrFeNi: still one face-centred cubic crystal, ductile and tough.",
  HEA, color="#b0b4ba", props=METAL)
N("Al05HEA", "Al0.5CoCrFeNi", "AlCo2Cr2Fe2Ni2",
  "Half a part of aluminium: the crystal can no longer hold it all, and hard body-centred cubic grains "
  "grow among the soft face-centred ones.", HEA, color="#9fa4aa", props=METAL)
N("Al1HEA", "AlCoCrFeNi", "AlCoCrFeNi",
  "Aluminium in equal part with the other four: the big aluminium atoms push the whole alloy over to a "
  "body-centred cubic crystal, hard, strong and brittle.", HEA, color="#8f949b", props=METAL)
N("Cantor", "Cantor Alloy", "CoCrFeMnNi",
  "Five metals in equal parts that stay one simple crystal: Brian Cantor's alloy (2004), the first "
  "high-entropy alloy. It gets tougher as it gets colder.", HEA, color="#a3a7ad", props=METAL)
N("CrCoNi", "CrCoNi Alloy", "CoCrNi",
  "Three metals in equal parts: a medium-entropy alloy, and at liquid-nitrogen temperature one of the "
  "toughest materials ever measured (2016).", HEA, color="#aeb2b8", props=METAL)
N("TripHEA", "Fe50Mn30Co10Cr10", "Fe5Mn3CoCr",
  "Half iron, with manganese, cobalt and chromium: a high-entropy alloy that is meant to be unstable. Under "
  "load part of it changes crystal, and that makes it both stronger and more ductile (2016).", HEA,
  color="#9a9ea4", props=METAL)
N("NbMoTaW", "NbMoTaW", "MoNbTaW",
  "Four refractory metals in equal parts (Senkov, 2010): a body-centred cubic alloy that keeps its strength "
  "above 1,600 C, hotter than any nickel superalloy can work.", HEA, color="#8c9097", props=METAL)
N("NbMoTaWV", "NbMoTaWV", "MoNbTaVW",
  "The four refractory metals with vanadium: smaller atoms in the mix strain the crystal and harden it "
  "further.", HEA, color="#8a8e95", props=METAL)
N("Senkov", "HfNbTaTiZr", "HfNbTaTiZr",
  "Five refractory metals in equal parts (Senkov, 2011): unlike most alloys this hot-strong, it can be "
  "rolled flat at room temperature.", HEA, color="#999ca3", props=METAL)
N("Nitinol", "Nitinol", "NiTi",
  "Nickel and titanium atom for atom: bent cold, it springs back to its old shape when warmed. Found at the "
  "Naval Ordnance Laboratory (1959) and named for it; now in stents and orthodontic wire.",
  "Nickel_titanium", color="#b4b6ba", props=METAL)
N("Invar", "Invar", "Fe16Ni9",
  "Iron with 36% nickel barely grows when it warms. Charles-Edouard Guillaume found it (1896) and won the "
  "1920 Nobel Prize in Physics for it: pendulums, measuring tapes and the masks of colour tubes.", "Invar",
  color="#a7aaaf", props=METAL)
N("Permalloy", "Permalloy", "FeNi4",
  "Four nickel to one iron: a magnet so soft a weak field turns it (Gustav Elmen, Bell Labs, 1914). It "
  "loaded the transatlantic telegraph cables and read the data on hard disks.", "Permalloy",
  color="#b2b4b8", props=METAL)
N("SmCo5", "SmCo5 Magnet", "SmCo5",
  "One samarium to five cobalt: Karl Strnat's rare-earth magnet (1966), the strongest of its day and still "
  "the one for hot places.", "Samarium–cobalt_magnet", color="#6f7278", props=METAL)
N("Sm2Co17", "Sm2Co17 Magnet", "Sm2Co17",
  "Two samarium to seventeen cobalt: the same two metals in another ratio, a stronger magnet that keeps its "
  "field to 350 C. Its cobalt is what put cobalt prices through the roof in 1978.", "Samarium–cobalt_magnet",
  color="#67696f", props=METAL)
N("Ni3Al", "Ni3Al", "Ni3Al",
  "Three nickel to one aluminium, ordered atom by atom: the gamma-prime phase that holds jet-engine "
  "superalloys together. It gets stronger as it gets hotter, up to about 700 C.", "Nickel_aluminide",
  color="#b8b9bc", props=METAL)
N("NiAl", "NiAl", "NiAl",
  "Nickel and aluminium atom for atom: melts at 1,638 C, hotter than either metal, and grows a skin of "
  "alumina that turbine blades wear as a bond coat.", "Nickel_aluminide", color="#c2c3c6", props=METAL)
N("Heusler", "Heusler Alloy", "Cu2MnAl",
  "Copper, manganese and aluminium, two to one to one: magnetic, though none of its metals is. Friedrich "
  "Heusler's puzzle (1903) was solved only when quantum mechanics came.", "Heusler_compound",
  color="#c9a27a", props=METAL)
N("Ni2MnGa", "Ni2MnGa", "Ni2MnGa",
  "Two nickel, one manganese, one gallium: a magnetic shape-memory alloy. A magnet bends it by several per "
  "cent and bends it back (1996).", "Magnetic_shape-memory_alloy", color="#adb0b4", props=METAL)
N("CuZrGlass", "CuZr Metallic Glass", "CuZr",
  "Copper and zirconium in equal parts, cooled fast enough to freeze before they crystallise: a metal with "
  "the disordered atoms of a glass, springy and hard.", GLASS, color="#b88f6a", props=METAL)
N("ZrGlass", "Zr55Cu30Al10Ni5 Glass", "Zr11Cu6Al2Ni",
  "Akihisa Inoue's zirconium glass: four metals of different sizes jam together so badly they cannot find a "
  "crystal, so a glass forms even in a thick casting.", GLASS, color="#a59b90", props=METAL)

ARC_MELT = 2600  # an arc on a water-cooled copper hearth, under argon

E6.reactions += [
    R("CoCrFeNi", "Co + Cr + Fe + Ni -> CoCrFeNi", ARCMELT,
      "Four metals weighed out in equal parts and arc-melted under argon, flipped and remelted until even.",
      wiki=HEA, T=ARC_MELT),
    R("Al0.25CoCrFeNi", "Al + 4 Co + 4 Cr + 4 Fe + 4 Ni -> Al025HEA", ARCMELT,
      "A quarter part of aluminium: the face-centred cubic crystal takes it in, and stays soft and tough.",
      wiki=HEA, T=ARC_MELT),
    R("Al0.5CoCrFeNi", "Al + 2 Co + 2 Cr + 2 Fe + 2 Ni -> Al05HEA", ARCMELT,
      "Half a part of aluminium: the same five metals now set as two crystals, soft and hard grains together.",
      wiki=HEA, T=ARC_MELT),
    R("AlCoCrFeNi", "Al + Co + Cr + Fe + Ni -> Al1HEA", ARCMELT,
      "Aluminium in equal part: the same five metals again, and a hard body-centred cubic alloy. In these "
      "three recipes only the ratio changes.", wiki=HEA, T=ARC_MELT),
    R("Cantor's Alloy", "Co + Cr + Fe + Mn + Ni -> Cantor", ARCMELT,
      "Brian Cantor (2004) melted five metals in equal parts expecting a tangle of phases, and got one simple "
      "crystal. The same year Jien-Wei Yeh named such alloys high-entropy: so many ways to mix that order "
      "can't win.", wiki=HEA, T=ARC_MELT),
    R("CrCoNi", "Co + Cr + Ni -> CrCoNi", ARCMELT,
      "Three of Cantor's five metals in equal parts: Ritchie and George found it tougher still, most of all "
      "near absolute zero.", wiki=HEA, T=ARC_MELT),
    R("Dual-Phase High-Entropy Alloy", "Cr + Co + 5 Fe + 3 Mn -> TripHEA", ARCMELT,
      "Tasan and Raabe (2016) leaned the mix towards iron so the alloy sits on the edge between two crystals: "
      "strained, it changes over, and gets both stronger and more ductile.", wiki=HEA, T=ARC_MELT),
    R("NbMoTaW", "Mo + Nb + Ta + W -> NbMoTaW", ARCMELT,
      "Oleg Senkov (2010) arc-melted four of the highest-melting metals in equal parts for parts hotter than "
      "jet engines run.", wiki=HEA, T=3000),
    R("NbMoTaWV", "Mo + Nb + Ta + V + W -> NbMoTaWV", ARCMELT,
      "Vanadium added to the four, in equal part: smaller atoms strain the crystal and harden it.",
      wiki=HEA, T=3000),
    R("HfNbTaTiZr", "Hf + Nb + Ta + Ti + Zr -> Senkov", ARCMELT,
      "Senkov's second refractory alloy (2011): five metals in equal parts that can be cold-rolled.",
      wiki=HEA, T=3000),
    R("Nitinol", "Ni + Ti -> Nitinol", ARCMELT,
      "William Buehler melted nickel and titanium atom for atom (1959). A strip folded at a meeting and warmed "
      "with a pipe lighter sprang flat again: shape memory.", wiki="Nickel_titanium", T=ARC_MELT),
    R("Guillaume's Invar", "16 Fe + 9 Ni -> Invar", ARCMELT,
      "Iron with 36% nickel by weight, sixteen atoms to nine: its magnetism cancels out the swelling heat "
      "would cause, so it hardly expands at all.", wiki="Invar", T=ARC_MELT),
    R("Elmen's Permalloy", "Fe + 4 Ni -> Permalloy", ARCMELT,
      "The same two metals, four nickel to one iron: not an alloy that ignores heat but one that follows the "
      "faintest magnetic field.", wiki="Permalloy", T=ARC_MELT),
    R("Strnat's Magnet", "Sm + 5 Co -> SmCo5", ARCMELT,
      "Karl Strnat (1966): samarium and cobalt one to five, the first rare-earth permanent magnet.",
      wiki="Samarium–cobalt_magnet", T=ARC_MELT),
    R("Sm2Co17", "2 Sm + 17 Co -> Sm2Co17", ARCMELT,
      "The same two metals, two to seventeen: more cobalt, a stronger magnet that works hotter.",
      wiki="Samarium–cobalt_magnet", T=ARC_MELT),
    R("Gamma Prime", "Al + 3 Ni -> Ni3Al", ARCMELT,
      "Three nickel to one aluminium, the ordered phase that keeps turbine blades from creeping in the heat.",
      wiki="Nickel_aluminide", T=ARC_MELT),
    R("Nickel Aluminide", "Al + Ni -> NiAl", ARCMELT,
      "One to one, the same two metals make another compound: higher-melting, lighter, and a coat that turns "
      "aside hot oxygen.", wiki="Nickel_aluminide", T=ARC_MELT),
    R("Heusler's Alloy", "Al + 2 Cu + Mn -> Heusler", ARCMELT,
      "Friedrich Heusler (1903): copper, manganese and aluminium, two to one to one, make a magnet of metals "
      "that are not magnetic.", wiki="Heusler_compound", T=ARC_MELT),
    R("Magnetic Shape Memory", "Ga + Mn + 2 Ni -> Ni2MnGa", ARCMELT,
      "Ullakko and O'Handley (1996): a Heusler alloy whose crystal twins move with a magnetic field, so a "
      "magnet changes its shape.", wiki="Magnetic_shape-memory_alloy", T=ARC_MELT),
    R("Copper-Zirconium Glass", "Cu + Zr -> CuZrGlass", ARCMELT,
      "Equal parts copper and zirconium, melted and sucked into a cold copper mould: two plain metals that "
      "freeze as a glass (2004).", wiki=GLASS, T=ARC_MELT),
    R("Inoue's Zirconium Glass", "2 Al + 6 Cu + Ni + 11 Zr -> ZrGlass", ARCMELT,
      "Akihisa Inoue's rule: three or more metals of very different sizes, mixed so they can't crystallise. "
      "Zr55Cu30Al10Ni5 casts as a glass centimetres thick.", wiki=GLASS, T=ARC_MELT),
]

# --------------------------------------------------------------------------------------------------
# Frameworks: the linkers first (ordinary vessels), then the frameworks (Solvothermal Reactor)
# --------------------------------------------------------------------------------------------------
N("H3BTC", "Trimesic Acid", "C9H6O6",
  "Benzene with three carboxylic acid groups spaced evenly round the ring: a three-armed linker.",
  "Trimesic_acid", smiles="OC(=O)c1cc(cc(c1)C(=O)O)C(=O)O")
N("H4DOBDC", "2,5-Dihydroxyterephthalic Acid", "C8H6O6",
  "Terephthalic acid with two hydroxyl groups: each end of the linker grips a metal with three oxygens.",
  PC("2,5-Dihydroxyterephthalic acid"), smiles="OC(=O)c1cc(O)c(cc1O)C(=O)O")
N("H3PZDC", "Pyrazole-3,5-dicarboxylic Acid", "C5H4N2O4",
  "A pyrazole ring with an acid group on each side: a bent linker that leaves a nitrogen free to hold "
  "water.", PC("3,5-Pyrazoledicarboxylic acid"), smiles="OC(=O)c1cc([nH]n1)C(=O)O")
N("DiBrBenzene", "1,4-Dibromobenzene", "C6H4Br2",
  "Benzene with bromine at opposite corners: the way into anything built on a straight benzene rod.",
  "1,4-Dibromobenzene", smiles="Brc1ccc(Br)cc1")
N("BDBA", "1,4-Benzenediboronic Acid", "C6H8B2O4",
  "A boronic acid at each end of a benzene ring: a straight linker that bonds by condensing, giving off "
  "water.", PC("1,4-Benzenediboronic acid"), smiles="OB(O)c1ccc(cc1)B(O)O")
N("HHTP", "Hexahydroxytriphenylene", "C18H12O6",
  "Three catechols fused into one flat disc: six hydroxyl groups in pairs at its three corners.",
  PC("2,3,6,7,10,11-Hexahydroxytriphenylene"), smiles="Oc1cc2c3cc(O)c(O)cc3c3cc(O)c(O)cc3c2cc1O")
N("NO2BDC", "2-Nitroterephthalic Acid", "C8H5NO6",
  "Terephthalic acid with a nitro group on the ring, on the way to the amino linker.",
  PC("2-Nitroterephthalic acid"), smiles="OC(=O)c1ccc(C(=O)O)c(c1)[N+](=O)[O-]")
N("NH2BDC", "2-Aminoterephthalic Acid", "C8H7NO4",
  "Terephthalic acid with an amino group: the same linker, with a handle to build on once the framework "
  "stands.", PC("2-Aminoterephthalic acid"), smiles="Nc1cc(ccc1C(=O)O)C(=O)O")

N("MOF2", "MOF-2", "Zn(C8H4O4)(H2O)",
  "Zinc pairs bridged by terephthalate in flat paddlewheel sheets: the same zinc and linker as MOF-5, one "
  "to one.", CARBOX, color="#eeeeea", balance="ZnC8H6O5")
N("IRMOF3", "IRMOF-3", "Zn4O(C8H5NO4)3",
  "MOF-5 built with the amino linker: the same cube, with an amino group in every edge to build on "
  "afterwards.", CARBOX, color="#f1e3a2", balance="Zn4C24H15N3O13")
N("HKUST1", "HKUST-1", "Cu3(C9H3O6)2",
  "Copper paddlewheels joined by trimesate in a cubic framework with two sizes of pore (Hong Kong, 1999). "
  "Blue when it holds water, deep violet-blue when emptied.", "HKUST-1", color="#2d63d6",
  balance="Cu3C18H6O12")
N("ZIF8", "ZIF-8", "Zn(C4H5N2)2",
  "Zinc and 2-methylimidazolate in the sodalite cage of a zeolite (Yaghi, 2006): a framework that shrugs "
  "off boiling water and solvents.", "Zeolitic_imidazolate_framework", color="#f3f3f0", balance="ZnC8H10N4")
N("ZIF67", "ZIF-67", "Co(C4H5N2)2",
  "ZIF-8 with cobalt in place of zinc: the same cage, purple.", "Zeolitic_imidazolate_framework",
  color="#6b3fa6", balance="CoC8H10N4")
N("UiO66", "UiO-66", "Zr6O4(OH)4(C8H4O4)6",
  "Clusters of six zirconium atoms, each held by twelve terephthalates (Oslo, 2008): one of the most stable "
  "frameworks known, unharmed by water or 500 C.", "UiO_MOFs", color="#f4f4f2", balance="Zr6C48H28O32")
N("UiO66NH2", "UiO-66-NH2", "Zr6O4(OH)4(C8H5NO4)6",
  "UiO-66 built with the amino linker: as stable, with an amino group to build on in every strut.",
  "UiO_MOFs", color="#f2e6b0", balance="Zr6C48H34N6O32")
N("MIL53", "MIL-53(Al)", "Al(OH)(C8H4O4)",
  "Chains of aluminium hydroxide tied by terephthalate (Ferey's group, 2002): a framework that breathes, its "
  "pores opening and closing with what fills them.", "MIL-53", color="#f4f4f4", balance="AlC8H5O5")
N("MIL101", "MIL-101(Cr)", "Cr3O(OH)(H2O)2(C8H4O4)3",
  "Chromium trimers and terephthalate built into giant cages 3 nanometres across (Ferey, 2005): one of the "
  "most porous solids made.", CARBOX, color="#4f8f3c", balance="Cr3C24H17O16")
N("MIL100", "MIL-100(Fe)", "Fe3O(OH)(H2O)2(C9H3O6)2",
  "Iron trimers and trimesate in giant cages (2007): a framework of iron and an acid the body can clear, "
  "tried as a carrier for medicines.", CARBOX, color="#c4692c", balance="Fe3C18H11O16")
N("MgMOF74", "Mg-MOF-74", "Mg2(C8H2O6)",
  "Magnesium in helical chains along hexagonal channels, each metal left one open seat: the framework that "
  "grabs carbon dioxide hardest.", CARBOX, color="#e8d46a", balance="Mg2C8H2O6")
N("CALF20", "CALF-20", "Zn2(C2H2N3)2(C2O4)",
  "Zinc, triazolate and oxalate (Calgary, 2021): cheap, stable in steam, and the first framework to "
  "capture carbon dioxide at plant scale, from a cement kiln's flue gas.", RETIC, color="#f2f2ee",
  balance="Zn2C6H4N6O4")
N("MOF303", "MOF-303", "Al(OH)(C5H2N2O4)",
  "Aluminium hydroxide chains and pyrazole dicarboxylate: a framework that fills with water from desert air "
  "at night and gives it up in the morning sun (Yaghi, 2018).", RETIC, color="#f5f5f5", balance="AlC5H3N2O5")
N("COF5", "COF-5", "C9H4BO2",  # per boron: the framework is (C9H4BO2)n
  "The first covalent organic framework (Yaghi, 2005): no metal at all, flat sheets of boronate rings "
  "stacked into channels, all of light elements.", "Covalent_organic_framework", color="#dcdcd8",
  balance="C54H24B6O12")

# MOF-5 was already in the game, made over a fire: it moves to the vessel that weighs, where its
# recipe can stand beside MOF-2's (the same three ingredients at another ratio).
_old = [r for r in E6.reactions if r.name == "Yaghi's MOF-5"]
if len(_old) != 1:
    raise SystemExit("authored_advanced: expected one Yaghi's MOF-5 to move")
E6.reactions.remove(_old[0])

SOLVO_T = {"MOF5": 100, "MOF2": 70, "HKUST1": 120, "ZIF8": 25, "UiO66": 120, "MIL53": 220, "MIL101": 220,
           "MIL100": 150, "MgMOF74": 125, "COF5": 100}

# the linkers the lab doesn't make yet: laboratory preparations, so in The Laboratory (whose
# steps the pacing doesn't count: these can be made long before the frameworks that use them)
E7.reactions += [
    R("Trimesic Acid", "Mesitylene + 6 HNO3 -> H3BTC + 6 NO + 6 H2O", FLASK,
      "Nitric acid boiled with mesitylene turns its three methyl groups into acid groups.",
      wiki="Trimesic_acid", T=170),
    R("Kolbe-Schmitt Dihydroxyterephthalic Acid", "Hydroquinone + 2 CO2 -> H4DOBDC", PRESS,
      "Hydroquinone and carbon dioxide under pressure with a base, as Kolbe and Schmitt made salicylic acid "
      "from phenol: one acid group on each side of the ring.", wiki="Kolbe–Schmitt_reaction", T=200, P=10),
    R("Pyrazoledicarboxylic Acid", "DMPz + 4 KMnO4 -> H3PZDC + 4 MnO2 + 4 KOH", FLASK,
      "Permanganate oxidises both methyl groups of 3,5-dimethylpyrazole to acid groups, and brown manganese "
      "dioxide falls out.", wiki=PC("3,5-Pyrazoledicarboxylic acid"), T=70),
    R("Brominating Bromobenzene", "Bromobenzene + Br2 -> DiBrBenzene + HBr", FLASK,
      "A second bromine goes on opposite the first: with iron as the catalyst, the para isomer crystallises "
      "out of the mixture.", wiki="1,4-Dibromobenzene"),
    R("Benzenediboronic Acid", "DiBrBenzene + 2 Mg + 2 TMB + 6 H2O -> BDBA + MgBr2 + MgOH2 + 6 Methanol", FLASK,
      "A Grignard reagent at each end of the ring, quenched with trimethyl borate and then water: a boronic "
      "acid at each end.", wiki=PC("1,4-Benzenediboronic acid")),
    R("Hexahydroxytriphenylene", "3 Catechol + 6 FeCl3 -> HHTP + 6 FeCl2 + 6 HCl", FLASK,
      "Iron(III) chloride joins three catechols round a central ring: an oxidative trimerisation.",
      wiki=PC("2,3,6,7,10,11-Hexahydroxytriphenylene")),
    R("Nitroterephthalic Acid", "TPA + HNO3 -> NO2BDC + H2O", FLASK,
      "Terephthalic acid in nitric and sulfuric acids takes one nitro group.",
      wiki=PC("2-Nitroterephthalic acid")),
    R("Aminoterephthalic Acid", "NO2BDC + 3 Fe + 6 HCl -> NH2BDC + 3 FeCl2 + 2 H2O", FLASK,
      "Iron and hydrochloric acid reduce the nitro group to an amino group, as Bechamp made aniline.",
      wiki=PC("2-Aminoterephthalic acid")),
]

E6.reactions += [
    R("Yaghi's MOF-5", "4 ZnNO32 + 3 TPA + H2O -> MOF5 + 8 HNO3", SOLVO,
      "Omar Yaghi (1999): zinc nitrate and terephthalic acid heated in a sealed solvent. Four zinc and one oxygen "
      "make each corner, three linkers its share of the edges, so the ratio is the cube's.", wiki="MOF-5",
      T=SOLVO_T["MOF5"]),
    R("MOF-2", "ZnNO32 + TPA + H2O -> MOF2 + 2 HNO3", SOLVO,
      "The same zinc, linker and water, one to one to one: no oxide corners, only paddlewheel sheets. The ratio "
      "decides which framework grows.", wiki=CARBOX, T=SOLVO_T["MOF2"]),
    R("IRMOF-3", "4 ZnNO32 + 3 NH2BDC + H2O -> IRMOF3 + 8 HNO3", SOLVO,
      "MOF-5's recipe with the amino linker (Eddaoudi and Yaghi, 2002): the isoreticular idea, same net, new "
      "strut.", wiki=CARBOX),
    R("HKUST-1", "3 Cu(NO3)2 + 2 H3BTC -> HKUST1 + 6 HNO3", SOLVO,
      "Three copper to two trimesates: each copper pair a paddlewheel, each linker three-armed (Chui and "
      "Williams, Hong Kong, 1999).", wiki="HKUST-1", T=SOLVO_T["HKUST1"]),
    R("ZIF-8", "ZnNO32 + 2 MeImidazole2 -> ZIF8 + 2 HNO3", SOLVO,
      "One zinc to two 2-methylimidazoles: each zinc held by four linkers at the angle of a zeolite's silicon "
      "(Park and Yaghi, 2006). It even forms at room temperature.", wiki="Zeolitic_imidazolate_framework",
      T=SOLVO_T["ZIF8"]),
    R("ZIF-67", "CoNO32 + 2 MeImidazole2 -> ZIF67 + 2 HNO3", SOLVO,
      "Cobalt nitrate in place of zinc's: the same ratio and the same cages, in purple.",
      wiki="Zeolitic_imidazolate_framework", T=SOLVO_T["ZIF8"]),
    R("UiO-66", "6 ZrCl4 + 6 TPA + 8 H2O -> UiO66 + 24 HCl", SOLVO,
      "Zirconium chloride and terephthalic acid, six to six with water for the cluster's oxygens (Cavka and "
      "Lillerud, Oslo, 2008).", wiki="UiO_MOFs", T=SOLVO_T["UiO66"]),
    R("UiO-66-NH2", "6 ZrCl4 + 6 NH2BDC + 8 H2O -> UiO66NH2 + 24 HCl", SOLVO,
      "UiO-66's recipe with the amino linker.", wiki="UiO_MOFs", T=SOLVO_T["UiO66"]),
    R("MIL-53", "Al(NO3)3 + TPA + H2O -> MIL53 + 3 HNO3", SOLVO,
      "Aluminium nitrate, terephthalic acid and water, one each: chains of aluminium hydroxide, tied side by side "
      "(Gerard Ferey's group, 2002).", wiki="MIL-53", T=SOLVO_T["MIL53"]),
    R("MIL-101", "3 CrNO33 + 3 TPA + 4 H2O -> MIL101 + 9 HNO3", SOLVO,
      "Chromium nitrate and terephthalic acid, three to three, hot in water: cages big enough to hold a protein "
      "(Ferey, 2005).", wiki=CARBOX, T=SOLVO_T["MIL101"]),
    R("MIL-100", "3 Fe(NO3)3 + 2 H3BTC + 4 H2O -> MIL100 + 9 HNO3", SOLVO,
      "Iron trimers and the three-armed linker, three to two (Horcajada and Ferey, 2007).", wiki=CARBOX,
      T=SOLVO_T["MIL100"]),
    R("Mg-MOF-74", "2 Mg(NO3)2 + H4DOBDC -> MgMOF74 + 4 HNO3", SOLVO,
      "Two magnesium to each linker, which grips them with all six of its oxygens: honeycomb channels lined with "
      "bare metal.", wiki=CARBOX, T=SOLVO_T["MgMOF74"]),
    R("CALF-20", "2 Triazole124 + Oxalic + 2 ZnNO32 -> CALF20 + 4 HNO3", SOLVO,
      "Zinc, triazole and oxalic acid, two to two to one (Shimizu's group, Calgary, 2021): a framework cheap "
      "enough to build a carbon-capture plant from.", wiki=RETIC),
    R("MOF-303", "AlCl3 + H3PZDC + H2O -> MOF303 + 3 HCl", SOLVO,
      "Aluminium chloride and pyrazoledicarboxylic acid in water: Yaghi's water harvester, tested in the "
      "Arizona desert.", wiki=RETIC),
    R("COF-5", "3 BDBA + 2 HHTP -> COF5 + 12 H2O", SOLVO,
      "Boronic acids and catechols condense in a sealed tube, giving off water (Cote and Yaghi, 2005). Three to "
      "two, so every bond can close: frameworks without metal.", wiki="Covalent_organic_framework",
      T=SOLVO_T["COF5"]),
]


# --------------------------------------------------------------------------------------------------
# The Tube Furnace and the Glovebox open the next three families
# --------------------------------------------------------------------------------------------------
MILESTONES += [
    Milestone("LiCoO2", unlock=(TUBE,),
              message="Goodenough's cathode is a ceramic: weighed oxides and carbonates, ground and fired. The Tube "
                      "Furnace is unlocked, where the gas around the powder decides as much as the heat."),
    Milestone("HKUST1", unlock=(GLOVE,),
              message="Emptied of water, HKUST-1 turns violet, and takes water back from damp air at once. The "
                      "Glovebox is unlocked: dry argon, worked through rubber gloves, for what air or water spoils."),
]

# the cuprates' furnace: YBCO moves to it from the fire, where it can stand beside its green phase
_ybco = [r for r in E6.reactions if r.name == "YBCO Ceramic"]
if len(_ybco) != 1:
    raise SystemExit("authored_advanced: expected one YBCO Ceramic to move")
_ybco[0].process = TUBE
_ybco[0].desc = ("Paul Chu and Maw-Kuen Wu (1987): yttrium oxide, barium carbonate and copper oxide weighed out one "
                 "to four to six, fired, then cooled slowly in oxygen. It superconducts at 93 K, above the boiling "
                 "point of liquid nitrogen.")

# --------------------------------------------------------------------------------------------------
# Superconductors (Tube Furnace, then the Cryostat)
# --------------------------------------------------------------------------------------------------
CUPRATE = "Cuprate_superconductor"
BSCCO = "Bismuth_strontium_calcium_copper_oxide"

N("Y211", "Yttrium Barium Cuprate (Green Phase)", "Y2BaCuO5",
  "The green phase: the same three oxides as YBCO, yttrium-rich. It doesn't superconduct, but grains of it "
  "inside YBCO pin magnetic fields in place.", "Yttrium_barium_copper_oxide", color="#3f8f45")
N("Bi2201", "Bi-2201", "Bi2Sr2CuO6",
  "Bismuth strontium cuprate with one copper-oxide layer in each slab: superconducts only below about 20 K.",
  BSCCO, color="#2b2b30")
N("Bi2212", "Bi-2212", "Bi2Sr2CaCu2O8",
  "Two copper-oxide layers to a slab, with calcium between: superconducts at about 85 K (Hiroshi Maeda, 1988).",
  BSCCO, color="#26262b")
N("Bi2223", "Bi-2223", "Bi2Sr2Ca2Cu3O10",
  "Three copper-oxide layers to a slab: superconducts at 110 K. Packed in silver tubes and rolled, it was the "
  "first high-temperature superconducting wire.", BSCCO, color="#222226")
N("Hg1223", "Hg-1223", "HgBa2Ca2Cu3O8",
  "Mercury barium calcium cuprate (Schilling, Zurich, 1993): at 133 K the highest superconducting temperature "
  "at ordinary pressure, and above 150 K when squeezed.", CUPRATE, color="#1f1f24")
N("MgB2", "Magnesium Diboride", "MgB2",
  "A cheap black powder sold for decades before Jun Akimitsu's group found it superconducts at 39 K (2001): "
  "wire for magnets that need no liquid helium.", "Magnesium_diboride", color="#3a3a40")
N("FeSe", "Iron Selenide", "FeSe",
  "The simplest iron superconductor (2008): flat layers of iron and selenium, superconducting below 8 K, and "
  "far hotter as a single layer on strontium titanate.", "Iron(II)_selenide", color="#4a4a52")
N("Nb3Sn", "Niobium-Tin", "Nb3Sn",
  "Three niobium to one tin: a brittle superconductor that keeps working in fields that defeat niobium-titanium. "
  "ITER's magnets are wound from it.", "Niobium–tin", color="#8d9097", props=METAL)
N("HTSCable", "Superconducting Cable", "mixture",
  "Superconducting tape in a sleeve of liquid nitrogen: a cable that carries several times the current of a "
  "copper one its size, with no loss to heat.", "Superconducting_wire", color="#9aa6b2", balance="YBa2Cu3O7")

E6.reactions += [
    R("The Green Phase", "Y2O3 + BaCO3 + CuO -> Y211 + CO2", TUBE,
      "The same three ingredients as YBCO, one to one to one: too much yttrium, and green Y2BaCuO5 forms, which "
      "never superconducts.", wiki="Yttrium_barium_copper_oxide", T=950),
    R("Bi-2201", "Bi2O3 + 2 SrCO3 + CuO -> Bi2201 + 2 CO2", TUBE,
      "Bismuth oxide, strontium carbonate and copper oxide, one to two to one: one copper-oxide layer per slab.",
      wiki=BSCCO, T=850),
    R("Maeda's Bi-2212", "Bi2O3 + 2 SrCO3 + CaCO3 + 2 CuO -> Bi2212 + 3 CO2", TUBE,
      "Hiroshi Maeda (1988) added calcium: one to two to one to two gives two copper-oxide layers per slab and a "
      "superconductor at 85 K.", wiki=BSCCO, T=860),
    R("Bi-2223", "Bi2O3 + 2 SrCO3 + 2 CaCO3 + 3 CuO -> Bi2223 + 4 CO2", TUBE,
      "The same four ingredients, one to two to two to three: three layers per slab, and 110 K. More calcium and "
      "copper, a higher temperature: the ratio is the layer count.", wiki=BSCCO, T=850),
    R("Schilling's Hg-1223", "HgO + 2 BaO + 2 CaO + 3 CuO -> Hg1223", TUBE,
      "The oxides sealed in a quartz tube so the mercury can't escape, and fired (Schilling, 1993): the record "
      "for a superconductor at ordinary pressure.", wiki=CUPRATE, T=800),
    R("Akimitsu's Magnesium Diboride", "Mg + 2 B -> MgB2", TUBE,
      "Magnesium and boron, one to two, sealed in a tantalum tube under argon and fired: a 39 K superconductor "
      "from two light, cheap elements (2001).", wiki="Magnesium_diboride", T=900),
    R("Iron Selenide", "Fe + Se -> FeSe", TUBE,
      "Iron and selenium atom for atom in a sealed quartz ampoule (Hsu and Wu, 2008): the iron-based "
      "superconductors' simplest member.", wiki="Iron(II)_selenide", T=700),
    R("Kunzler's Niobium-Tin", "3 Nb + Sn -> Nb3Sn", TUBE,
      "Niobium and tin, three to one, reacted at 700 C once the wire is wound, since Nb3Sn is too brittle to wind "
      "(Kunzler, Bell Labs, 1961).", wiki="Niobium–tin", T=700),
    R("Fusion Magnet", "Nb3Sn + LiquidHe -> SCMagnet", CRYO,
      "Niobium-tin coils in liquid helium carry currents and fields no copper could: ITER's toroidal-field magnets "
      "hold 11.8 tesla.", wiki="Niobium–tin", exact=False, T=-269),
    R("Superconducting Cable", "YBCO + LiquidN2 -> HTSCable", CRYO,
      "YBCO tape cooled in liquid nitrogen loses all resistance: cables like Essen's AmpaCity (2014) carry a city "
      "district's power in a pipe.", wiki="Superconducting_wire", exact=False, T=-196),
]

# --------------------------------------------------------------------------------------------------
# Energy materials (Tube Furnace, Glovebox)
# --------------------------------------------------------------------------------------------------
NMC = "Lithium_nickel_manganese_cobalt_oxides"
SSB = "Solid-state_battery"
CSPB = "Perovskite_nanocrystal"

N("NMC111", "NMC 111 Cathode", "Li3NiMnCoO6",
  "Lithium nickel manganese cobalt oxide with the three metals in equal parts (Ohzuku, 2001): a steady, safe "
  "cathode.", NMC, color="#2e2e33")
N("NMC811", "NMC 811 Cathode", "Li10Ni8MnCoO20",
  "Eight parts nickel to one each of manganese and cobalt: more charge per gram and less cobalt to mine, at the "
  "price of a cathode harder to keep stable.", NMC, color="#2b2b30")
N("LMO", "Lithium Manganese Oxide", "LiMn2O4",
  "The spinel cathode (Thackeray and Goodenough, 1983): manganese is cheap and plentiful, and its open 3D "
  "lattice lets lithium in and out fast.", "Lithium_ion_manganese_oxide_battery", color="#3a3a42")
N("LTO", "Lithium Titanate", "Li4Ti5O12",
  "An anode that barely changes size as lithium goes in and out: tens of thousands of fast charges.",
  "Lithium-titanate_battery", color="#f1f1f1")
N("LLZO", "LLZO Garnet", "Li7La3Zr2O12",
  "A ceramic that conducts lithium ions (Murugan, Thangadurai and Weppner, 2007): a solid electrolyte that "
  "lithium metal doesn't attack.", SSB, color="#ece8e0")
N("LPSCl", "Lithium Argyrodite", "Li6PS5Cl",
  "A sulfide glass-ceramic that conducts lithium ions about as well as a liquid electrolyte, for solid-state "
  "batteries. Damp air turns it to hydrogen sulfide.", SSB, color="#e8e2c8")
N("CsBr", "Caesium Bromide", "CsBr", "A colourless salt, clear to infrared light.", "Caesium_bromide")
N("PbBr2", "Lead(II) Bromide", "PbBr2", "A white, poisonous lead salt, the lead half of the bromide "
  "perovskites.", "Lead(II)_bromide")
N("CsPbBr3", "Caesium Lead Bromide", "CsPbBr3",
  "One caesium to one lead: an all-inorganic perovskite. As nanocrystals (Kovalenko, 2015) it glows a pure, "
  "saturated green.", CSPB, color="#f0b030")
N("Cs4PbBr6", "Cs4PbBr6", "Cs4PbBr6",
  "Four caesium to one lead: each lead bromide octahedron sits alone in a caesium lattice, a pale crystal.",
  CSPB, color="#f2eed8")
N("CsPb2Br5", "CsPb2Br5", "CsPb2Br5",
  "One caesium to two lead: the octahedra join into flat sheets, and the crystal is white, not green.", CSPB,
  color="#f4f2ea")
N("Bi2Te3", "Bismuth Telluride", "Bi2Te3",
  "Grey layered crystals that turn heat into electricity and back (Goldsmid, 1954): the heart of every Peltier "
  "cooler.", "Bismuth_telluride", color="#6c6e74")
N("YAG", "Yttrium Aluminium Garnet", "Y3Al5O12",
  "A hard, clear garnet made by people, not found in nature: the host crystal of lasers and phosphors.",
  "Yttrium_aluminium_garnet", color="#f4f4f0")
N("YAGCe", "YAG:Ce Phosphor", "Y3Al5O12",
  "YAG with a little cerium in it: it soaks up blue light and gives back yellow.", "Yttrium_aluminium_garnet",
  color="#f2d840")
N("WhiteLED", "White LED", "mixture",
  "A blue LED under a yellow phosphor: blue and yellow together look white (Shimizu, Nichia, 1996).",
  "Light-emitting_diode", color="#fffbe8", balance="InGaNY3Al5O12")

E6.reactions += [
    R("NMC 111", "6 Li2CO3 + 4 NiO + 4 MnO2 + 4 CoO + O2 -> 4 NMC111 + 6 CO2", TUBE,
      "Lithium carbonate and the three oxides fired in oxygen, nickel, manganese and cobalt in equal parts.",
      wiki=NMC, T=900),
    R("NMC 811", "5 Li2CO3 + 8 NiO + MnO2 + CoO + 2 O2 -> NMC811 + 5 CO2", TUBE,
      "The same five ingredients with the dial turned to nickel, eight to one to one: more capacity, less cobalt. "
      "The ratio is the cathode.", wiki=NMC, T=800),
    R("Thackeray's Spinel", "Li2CO3 + 2 MnO2 + Mn2O3 -> 2 LMO + CO2", TUBE,
      "Lithium carbonate with manganese in two oxidation states, fired in air: the spinel's own average of the "
      "two.", wiki="Lithium_ion_manganese_oxide_battery", T=800),
    R("Lithium Titanate", "2 Li2CO3 + 5 TiO2 -> LTO + 2 CO2", TUBE,
      "Lithium carbonate and titania, two to five, fired: the zero-strain anode.", wiki="Lithium-titanate_battery",
      T=850),
    R("LLZO Garnet", "7 Li2CO3 + 3 La2O3 + 4 ZrO2 -> 2 LLZO + 7 CO2", TUBE,
      "Seven to three to four, fired hot enough to make the garnet cubic, the form that conducts.", wiki=SSB,
      T=1200),
    R("Argyrodite Electrolyte", "10 Li2S + P4S10 + 4 LiCl -> 4 LPSCl", GLOVE,
      "Lithium sulfide, phosphorus pentasulfide and lithium chloride, ten to one to four, milled and annealed "
      "under argon (Deiseroth, 2008).", wiki=SSB, T=550),
    R("Caesium Lead Bromide", "CsBr + PbBr2 -> CsPbBr3", GLOVE,
      "Caesium and lead bromides one to one: the green-glowing perovskite.", wiki=CSPB),
    R("Cs4PbBr6", "4 CsBr + PbBr2 -> Cs4PbBr6", GLOVE,
      "Four to one, the same two salts: isolated octahedra, a different crystal.", wiki=CSPB),
    R("CsPb2Br5", "CsBr + 2 PbBr2 -> CsPb2Br5", GLOVE,
      "One to two: layers. Three ratios, three crystals from two salts.", wiki=CSPB),
    R("Bismuth Telluride", "2 Bi + 3 Te -> Bi2Te3", TUBE,
      "Bismuth and tellurium, two to three, melted in a sealed ampoule and cooled slowly.", wiki="Bismuth_telluride",
      T=600),
    R("Yttrium Aluminium Garnet", "3 Y2O3 + 5 Alumina -> 2 YAG", TUBE,
      "Yttria and alumina three to five: the garnet. Off that ratio, perovskite and monoclinic phases come with it.",
      wiki="Yttrium_aluminium_garnet", T=1500),
    R("Cerium-Doped YAG", "YAG + CeO2 -> YAGCe", TUBE,
      "A little ceria fired into the garnet in hydrogen, so the cerium stays Ce3+, the ion that glows yellow.",
      wiki="Yttrium_aluminium_garnet", exact=False, T=1500),
    R("Nichia's White LED", "BlueLED + YAGCe -> WhiteLED", CVD,
      "Yellow phosphor laid over a blue gallium nitride chip: Nichia's white LED (1996), now in almost every "
      "lamp.", wiki="Light-emitting_diode", exact=False),
]

# --------------------------------------------------------------------------------------------------
# Nanomaterials, 2D and ceramics (Tube Furnace, Glovebox)
# --------------------------------------------------------------------------------------------------
MAX = "MAX_phases"
QD = "Quantum_dot"
SICF = "Silicon_carbide_fibers"

N("MoS2Mono", "Monolayer MoS2", "MoS2",
  "Molybdenum disulfide one molecule thick: unlike graphene it has a band gap, so it can switch (Kis, 2011).",
  "Molybdenum_disulfide", color="#4d4f6a")
N("Ti3AlC2", "Ti3AlC2", "Ti3AlC2",
  "A MAX phase: three layers of titanium carbide between sheets of aluminium. A ceramic that machines like a "
  "metal.", MAX, color="#7a7c80")
N("Ti2AlC", "Ti2AlC", "Ti2AlC",
  "The same three elements, two layers of titanium carbide between the aluminium sheets.", MAX,
  color="#83858a")
N("Ti3C2", "Ti3C2 MXene", "Ti3C2",
  "Ti3AlC2 with the aluminium etched out (Gogotsi and Barsoum, 2011): flakes of titanium carbide a few atoms "
  "thick that conduct like a metal and swell like clay.", "MXenes", color="#3b3c40")
N("CdSeQD", "CdSe Quantum Dots", "CdSe",
  "Cadmium selenide crystals a few nanometres across: the smaller the dot, the bluer it glows. Bawendi, Brus "
  "and Ekimov shared the 2023 Nobel Prize for them.", QD, color="#e85a2a")
N("InCl3", "Indium(III) Chloride", "InCl3", "A white salt, the usual indium source for indium phosphide.",
  "Indium(III)_chloride")
N("PTMS3", "Tris(trimethylsilyl)phosphine", "C9H27PSi3",
  "Phosphorus wrapped in three trimethylsilyl groups: a liquid that catches fire in air, and a clean source of "
  "phosphide ions.", "Tris(trimethylsilyl)phosphine", smiles="C[Si](C)(C)P([Si](C)(C)C)[Si](C)(C)C")
N("InPQD", "InP Quantum Dots", "InP",
  "Indium phosphide nanocrystals: quantum dots without cadmium, for television screens.", QD, color="#d84a5a")
N("InPZnS", "InP/ZnS Quantum Dots", "InPZnS",
  "Indium phosphide cores in shells of zinc sulfide: the shell keeps the glow from leaking away, so they shine "
  "bright and pure.", QD, color="#e8506a")
N("ZrB2", "Zirconium Diboride", "ZrB2",
  "An ultra-high-temperature ceramic: melts above 3,200 C and conducts heat well, for the leading edges of "
  "hypersonic craft.", "Zirconium_diboride", color="#8a8a92")
N("PDMSi", "Polydimethylsilane", "(C2H6Si)n",
  "A chain of silicon atoms each carrying two methyl groups: no oxygen in it, unlike the silicones.",
  "Polysilane", color="#f2f2f2", balance="C2H6Si")
N("PCS", "Polycarbosilane", "(C2H6Si)n",
  "Polydimethylsilane rearranged in heat so carbon joins the backbone: a polymer that can be spun and fired to "
  "silicon carbide.", SICF, color="#f0ead8", balance="C2H6Si")
N("SiCFibre", "SiC Fibre", "SiC",
  "Silicon carbide spun as fibre (Yajima, 1975): strong and stiff at 1,300 C, woven into the hot parts of jet "
  "engines.", SICF, color="#4a4a4e")

E6.reactions += [
    R("Monolayer MoS2", "2 MoO3 + 7 S -> 2 MoS2Mono + 3 SO2", TUBE,
      "Molybdenum oxide and sulfur vapour, two to seven, in a tube furnace under argon: triangles of MoS2 one "
      "layer thick grow on the wafer downstream.", wiki="Molybdenum_disulfide", T=750),
    R("Ti3AlC2", "Al + 2 Graphite + 3 Ti -> Ti3AlC2", TUBE,
      "Titanium, aluminium and graphite, three to one to two, sintered under argon.", wiki=MAX, T=1400),
    R("Ti2AlC", "Al + Graphite + 2 Ti -> Ti2AlC", TUBE,
      "The same three elements two to one to one: one fewer carbide layer. The layer count is the ratio.",
      wiki=MAX, T=1400),
    R("Etching MXene", "2 Ti3AlC2 + 6 LiF + 6 HCl -> 2 Ti3C2 + 2 AlF3 + 6 LiCl + 3 H2", FLASK,
      "Lithium fluoride in hydrochloric acid makes hydrofluoric acid in the pot, which eats the aluminium out from "
      "between the carbide layers (Ghidiu, 2014).", wiki="MXenes", T=35),
    R("Hot-Injection Quantum Dots", "CdO + 2 OleicAcid + Se -> CdSeQD + H2O", GLOVE,
      "Cadmium oleate hot, selenium injected all at once: every dot starts growing together, so all are one size "
      "(Murray, Norris and Bawendi, 1993; Peng's cadmium oxide route, 2001).", wiki=QD, exact=False, T=250),
    R("InP Quantum Dots", "InCl3 + PTMS3 -> InPQD + 3 Me3SiCl", GLOVE,
      "Indium chloride and the silyl phosphine, one to one, under argon: indium phosphide nanocrystals.",
      wiki=QD, T=180),
    R("InP/ZnS Core-Shell Dots", "InPQD + ZnCl2 + H2S -> InPZnS + 2 HCl", GLOVE,
      "A shell of zinc sulfide grown over each core, one to one to one: the dots in cadmium-free QLED screens.",
      wiki=QD, T=220),
    R("Zirconium Diboride", "2 ZrO2 + B4C + 3 Graphite -> 2 ZrB2 + 4 CO", TUBE,
      "Zirconia, boron carbide and carbon, two to one to three, reduced together under argon.",
      wiki="Zirconium_diboride", T=1600),
    R("Polydimethylsilane", "Me2SiCl2 + 2 Na -> PDMSi + 2 NaCl", FLASK,
      "Dimethyldichlorosilane stripped of its chlorine by molten sodium: the silicon atoms join in a chain.",
      wiki="Polysilane", T=110),
    R("Kumada Rearrangement", "PDMSi -> PCS", PRESS,
      "Heated to 450 C in an autoclave, polydimethylsilane rearranges: a CH2 slips between each pair of silicons.",
      wiki=SICF, T=450),
    R("Yajima's SiC Fibre", "PCS -> SiCFibre + Methane + H2", TUBE,
      "Polycarbosilane spun into fibre, cured in air, and fired under nitrogen (Seishi Yajima, 1975).", wiki=SICF,
      exact=False, T=1300),
]

# the precursors the lab doesn't make yet (The Laboratory)
E7.reactions += [
    R("Caesium in Bromine", "2 Cs + Br2 -> 2 CsBr", HEAT,
      "Caesium burns in bromine vapour to its bromide.", wiki="Caesium_bromide"),
    R("Lead Bromide", "PbNO32 + 2 KBr -> PbBr2 + 2 KNO3", MIX,
      "Potassium bromide poured into lead nitrate: white lead bromide falls out.", wiki="Lead(II)_bromide"),
    R("Indium in Chlorine", "2 In + 3 Cl2 -> 2 InCl3", HEAT,
      "Indium burns in chlorine to its white trichloride.", wiki="Indium(III)_chloride"),
    R("Silyl Phosphine", "P4 + 12 Na + 12 Me3SiCl -> 4 PTMS3 + 12 NaCl", FLASK,
      "White phosphorus and sodium-potassium alloy in a solvent, then chlorotrimethylsilane, all under argon.",
      wiki="Tris(trimethylsilyl)phosphine"),
]
