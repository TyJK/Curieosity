// src/data/common.rs

use serde::{Deserialize, Serialize};

// ... (ProcessType, Condition, Property, MatterState enums are unchanged) ...

/// The vessels a player can put on the bench. Each belongs to a family (Heat, Mix...)
/// at a tier; see `VESSEL_SPECS`. (The first twelve names are the original processes and
/// stay as they are: saves and the scraped library refer to them.)
#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Hash)]
pub enum ProcessType {
    Mix,
    Heat,
    Cool,
    Electrolysis,
    Catalysis,
    Pressurize,
    Smelting,
    Distillation,
    Irradiate,
    Polymerize,
    Wait,
    ApplyCurrent,
    // tier II and up, and the two newer families
    Flask,
    BlastFurnace,
    ArcFurnace,
    AirLiquefier,
    Column,
    ElectrolyticCell,
    NuclearReactor,
    Cyclotron,
    Cracker,
    HighPressure,
    DiamondPress,
    Fermenter,
    Bioreactor,
    CrystalPuller,
    CvdChamber,
    Centrifuge,
    Ultracentrifuge,
    Cryostat,
    // the advanced vessels, where the amounts are part of the recipe
    ArcMelter,
    Solvothermal,
    TubeFurnace,
    Glovebox,
}

/// One vessel: its name, family, tier within the family, and art.
#[derive(Debug, Clone)]
pub struct VesselSpec {
    pub name: &'static str,
    pub process: ProcessType,
    /// the family ("Heat", "Mix"...): a vessel can run anything its family does at its tier
    /// or below
    pub category: &'static str,
    pub tier: u8,
    pub art: &'static str,
    /// whether the card has a catalyst slot
    pub catalyst_slot: bool,
    /// why the discovery that unlocks it makes it possible (one sentence, shown when it
    /// unlocks and when a locked one is tapped)
    pub why: &'static str,
}

const fn v(
    name: &'static str,
    process: ProcessType,
    category: &'static str,
    tier: u8,
    art: &'static str,
    catalyst_slot: bool,
    why: &'static str,
) -> VesselSpec {
    VesselSpec { name, process, category, tier, art, catalyst_slot, why }
}

/// Every vessel, in the order the vessel picker shows their families (roughly the order they unlock).
pub const VESSEL_SPECS: &[VesselSpec] = &[
    v("Mortar", ProcessType::Mix, "Mix", 1, "mortar", false, "Grinding and mixing by hand: the oldest chemistry there is."),
    v("Fire", ProcessType::Heat, "Heat", 1, "fire", false, "An open fire: the first way people changed what things are made of."),
    v("Fermenter", ProcessType::Fermenter, "Biology", 1, "fermenter", false, "Bronze Age cities stored grain and fruit in sealed jars and vats, and brewers and vintners let yeast turn the surplus into beer and wine."),
    v("Bloomery", ProcessType::Smelting, "Heat", 2, "bloomery", false, "Copper smelted from malachite taught furnace-building: a clay shaft with bellows gets hot enough to pull metals out of their ores."),
    v("Still", ProcessType::Distillation, "Distillation", 1, "still", false, "Iron Age craftsmen could make sealed pots with a long cooled spout: vapour boiled off one side condenses back to liquid on the other."),
    v("Ice Bath", ProcessType::Cool, "Cool", 1, "ice_bath", false, "Glass lets you watch a solution as it chills, so cold becomes a tool: crystals grow out of a cooled solution."),
    v("Irradiator", ProcessType::Irradiate, "Radiation", 1, "irradiator", false, "Silver chloride darkens in sunlight: proof that light itself can drive a reaction."),
    v("Glass Flask", ProcessType::Flask, "Mix", 2, "flask", false, "Nitric acid eats metal and glazed pottery. Only glass holds strong acids, so careful wet chemistry moves into glass flasks."),
    v("Voltaic Cell", ProcessType::Electrolysis, "Electrolysis", 1, "voltaic_cell", false, "A battery gives a steady electric current, and current can pull compounds apart into their elements."),
    v("Catalyst Bed", ProcessType::Catalysis, "Catalysis", 1, "catalyst_bed", true, "Platinum makes reactions go without being used up (Döbereiner's lamp, 1823), so a bed of catalyst is worth building."),
    v("Polymer Reactor", ProcessType::Polymerize, "Polymer", 1, "polymer_reactor", false, "Vulcanised rubber showed that long chains of molecules are a material of their own; making them on purpose takes a reactor."),
    v("Blast Furnace", ProcessType::BlastFurnace, "Heat", 3, "blast_furnace", false, "Coke is strong enough to carry the weight of a tall furnace's charge, where charcoal would crush, and coal was plentiful where the forests had run out: iron by the ton."),
    v("Fractionating Column", ProcessType::Column, "Distillation", 2, "column", false, "Coal tar holds many liquids that boil close together; parting out pure benzene takes a tall column."),
    v("Electrolytic Cell", ProcessType::ElectrolyticCell, "Electrolysis", 2, "electrolytic_cell", false, "The dynamo makes electric current by the ton, enough for industrial electrolysis of salt and alumina."),
    v("Centrifuge", ProcessType::Centrifuge, "Separation", 1, "centrifuge", false, "Sugar mills spun their syrup in perforated baskets to throw off the molasses: spinning separates what settles too slowly."),
    v("Air Liquefier", ProcessType::AirLiquefier, "Cool", 2, "air_liquefier", false, "Dry ice showed a gas can be frozen solid; compressing and cooling can turn every gas, air included, into a liquid."),
    v("Autoclave", ProcessType::Pressurize, "Pressure", 1, "autoclave", false, "Pig iron cast into thick vessels holds steam under pressure: Papin's digester, the first pressure cooker, becomes the autoclave. Hospitals sterilise in the same sealed vessel: steam under pressure gets hotter than boiling water."),
    v("Arc Furnace", ProcessType::ArcFurnace, "Heat", 4, "arc_furnace", false, "Henri Moissan, who isolated fluorine, built an electric arc furnace that reaches 3,500 C."),
    v("Cryostat", ProcessType::Cryostat, "Cool", 3, "cryostat", false, "Helium, the last gas still to be liquefied, needs vacuum flasks nested inside each other and cooled stage by stage: Kamerlingh Onnes's Leiden cryostat (1908) reached 4 degrees above absolute zero."),
    v("High-Pressure Reactor", ProcessType::HighPressure, "Pressure", 2, "high_pressure", true, "Alloy steel strong enough to hold 200 atmospheres while hot makes high-pressure chemistry like ammonia synthesis possible."),
    v("Catalytic Cracker", ProcessType::Cracker, "Catalysis", 2, "cracker", true, "Motor cars wanted more gasoline than crude oil holds, so catalysts crack heavy oil into it."),
    v("Bioreactor", ProcessType::Bioreactor, "Biology", 2, "bioreactor", true, "The sulfa drugs proved chemistry could cure infections; penicillin then had to be grown by the vat."),
    v("Ultracentrifuge", ProcessType::Ultracentrifuge, "Separation", 2, "ultracentrifuge", false, "Separating the proteins of blood plasma needs far more spin than a sugar centrifuge gives."),
    v("Nuclear Reactor", ProcessType::NuclearReactor, "Radiation", 2, "nuclear_reactor", false, "Uranium metal fuels a chain reaction in a pile of graphite (Fermi, 1942)."),
    v("Crystal Puller", ProcessType::CrystalPuller, "Fabrication", 1, "crystal_puller", false, "Silicon this pure is worth growing into one flawless crystal, pulled slowly out of the melt."),
    v("Diamond Press", ProcessType::DiamondPress, "Pressure", 3, "diamond_press", true, "Cemented carbide anvils hold the 50,000 atmospheres that turn graphite into diamond."),
    v("CVD Chamber", ProcessType::CvdChamber, "Fabrication", 2, "cvd_chamber", true, "Transistors need thin films laid down almost atom by atom: chemical vapour deposition."),
    v("Arc Melter", ProcessType::ArcMelter, "Heat", 5, "arc_melter", false, "Weighed metals melted together under argon on a water-cooled copper hearth, flipped and remelted until even: an arc melter makes an alloy of exactly the proportions put in."),
    v("Solvothermal Reactor", ProcessType::Solvothermal, "Mix", 3, "solvothermal", false, "A Teflon-lined steel vessel holds a hot solvent above its boiling point for days, long enough for metal ions and organic linkers to settle into crystals with pores of one exact size."),
    v("Tube Furnace", ProcessType::TubeFurnace, "Fabrication", 3, "tube_furnace", true, "Ceramic oxides like Goodenough's cathode are ground, weighed and fired in a quartz tube through which a chosen gas flows: oxygen, argon or hydrogen. In it the proportions are the recipe, and the gas sets what forms."),
    v("Glovebox", ProcessType::Glovebox, "Mix", 4, "glovebox", false, "Lead halide perovskites spoil in damp air, and lithium sulfides and quantum dots in any air at all: a sealed box of dry argon, worked through rubber gloves. In it the proportions are the recipe."),
    v("Cyclotron", ProcessType::Cyclotron, "Radiation", 3, "cyclotron", false, "Reaching elements beyond neptunium means firing particles at targets, and a cyclotron accelerates them."),
];

impl ProcessType {
    pub fn spec(&self) -> Option<&'static VesselSpec> {
        VESSEL_SPECS.iter().find(|s| &s.process == self)
    }
    /// The family; processes with no vessel are their own family.
    pub fn family(&self) -> &'static str {
        self.spec().map(|s| s.category).unwrap_or("Other")
    }
    pub fn tier(&self) -> u8 {
        self.spec().map(|s| s.tier).unwrap_or(1)
    }
    /// Whether the vessel weighs what goes in: its recipes are their ingredients and the
    /// ratio between them, so a different ratio of the same ingredients can be another
    /// recipe, and a ratio no recipe has doesn't react.
    pub fn weighs(&self) -> bool {
        matches!(
            self,
            ProcessType::ArcMelter | ProcessType::Solvothermal | ProcessType::TubeFurnace | ProcessType::Glovebox
        )
    }
    pub fn has_catalyst_slot(&self) -> bool {
        self.spec().is_some_and(|s| s.catalyst_slot)
    }
    /// Why the discovery that unlocks this vessel makes it possible ("" if it has no vessel).
    pub fn why(&self) -> &'static str {
        self.spec().map(|s| s.why).unwrap_or("")
    }
    /// The vessels of this one's family, highest tier first.
    pub fn family_members(&self) -> Vec<&'static VesselSpec> {
        let fam = self.family();
        let mut m: Vec<&'static VesselSpec> = VESSEL_SPECS.iter().filter(|s| s.category == fam).collect();
        m.sort_by_key(|x| std::cmp::Reverse(x.tier));
        m
    }
}

/// "a" or "an" for a word as it is said: an Ice Bath, a Unit, an Hour, an NMR tube.
pub fn article(word: &str) -> &'static str {
    let w = word.trim_start();
    let lower = w.to_lowercase();
    // spoken as letters (NMR, X-ray): the letter's name decides
    let mut chars = w.chars();
    let acronym = matches!((chars.next(), chars.next()), (Some(a), Some(b))
        if a.is_ascii_uppercase() && (b.is_ascii_uppercase() || b.is_ascii_digit() || b == '-'));
    let vowel = if acronym {
        lower.starts_with(['a', 'e', 'f', 'h', 'i', 'l', 'm', 'n', 'o', 'r', 's', 'x'])
    } else if ["hour", "honest", "honou", "honor", "heir"].iter().any(|p| lower.starts_with(p)) {
        true
    } else if ["uni", "use", "usu", "uti", "ure", "uri", "uro", "ubiq", "eu", "one", "once"]
        .iter()
        .any(|p| lower.starts_with(p))
    {
        false
    } else {
        lower.starts_with(['a', 'e', 'i', 'o', 'u'])
    };
    if vowel {
        "an"
    } else {
        "a"
    }
}

/// The reference a page leads with: its Wikipedia article if it has one, else its first
/// reference (PubChem, for compounds without an article of their own).
pub fn primary_reference(refs: &[(String, String)]) -> Option<&(String, String)> {
    refs.iter().find(|(_, url)| url.contains("wikipedia.org")).or_else(|| refs.first())
}

/// Specific conditions required for a reaction to occur.
/// Based on the GDD's technical implementation plan and
/// advanced process details.
#[derive(Debug, Deserialize, Clone, PartialEq)]
pub enum Condition {
    Temperature(f32),
    Pressure(f32),
    RequiresCatalyst(u32),
    RequiresSolvent(u32),
    RequiresPurity(f32),
}

/// Chemical properties that can be attached to a substance.
/// Based on the GDD's technical implementation plan and
/// advanced topics sections.
#[derive(Debug, Deserialize, Clone, PartialEq, Eq, Hash)]
pub enum Property {
    IsAcid,
    IsBase,
    IsMetal,
    IsCatalystFor(u32),
    IsRadioactive,
    IsMonomer,
    IsPolymer,
    IsElectrolyte,
    IsPhotochromic,
    /// A medicine: the Codex marks it and says how medicines are really made and taken.
    IsMedicine,
    /// A family of closely related compounds treated as one; its formula is a typical member's.
    IsClass,
    /// Made and used at once, never kept (a diazonium salt, ozone): it isn't put on the shelf,
    /// and it breaks down in its vessel unless a link carries it straight into the next.
    IsTransient,
}

/// A commercial grade: how pure buyers of that grade expect it to be. Everything is sold at
/// technical grade; a substance's `grades` list the stricter ones it is also sold at. The
/// purities are the game's round figures for the usual standards (food codices,
/// pharmacopoeias, semiconductor specifications), whose real limits differ substance by substance.
#[derive(Debug, Deserialize, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Grade {
    Technical,
    Food,
    Pharmaceutical,
    Electronic,
}

impl Grade {
    /// The lowest purity (mass fraction) that still sells at this grade.
    pub fn min_purity(self) -> f32 {
        match self {
            Grade::Technical => 0.95,
            Grade::Food => 0.99,
            Grade::Pharmaceutical => 0.995,
            Grade::Electronic => 0.99999,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Grade::Technical => "Technical",
            Grade::Food => "Food",
            Grade::Pharmaceutical => "Pharmaceutical",
            Grade::Electronic => "Electronic",
        }
    }
}

/// The name of a UN dangerous-goods transport class ("3" is "Flammable liquid").
pub fn un_class_name(class: &str) -> Option<&'static str> {
    Some(match class {
        "1" => "Explosive",
        "2.1" => "Flammable gas",
        "2.2" => "Compressed gas",
        "2.3" => "Toxic gas",
        "3" => "Flammable liquid",
        "4.1" => "Flammable solid",
        "4.2" => "Spontaneously combustible",
        "4.3" => "Dangerous when wet",
        "5.1" => "Oxidiser",
        "5.2" => "Organic peroxide",
        "6.1" => "Toxic",
        "7" => "Radioactive",
        "8" => "Corrosive",
        "9" => "Miscellaneous (environmental hazard)",
        _ => return None,
    })
}

/// How a plant stores and moves a substance, from its state and transport class.
pub fn handling(state: MatterState, class: Option<&str>) -> &'static str {
    match class {
        Some("1") => "Licensed magazines, small lots, no sparks or friction",
        Some("2.3") => "Cylinders in closed, gas-detected rooms; breathing sets on hand",
        Some("2.1") => "Pressure cylinders or tanks, away from flames, earthed",
        Some("2.2") => "Pressure cylinders, chained upright",
        Some("3") => "Earthed drums or tanks, away from sparks and heat",
        Some("4.1") => "Dry and cool, away from flames",
        Some("4.2") => "Under nitrogen or oil, away from air",
        Some("4.3") => "Bone dry, sealed, under nitrogen",
        Some("5.1") => "Apart from fuels and organics",
        Some("5.2") => "Refrigerated, apart from fuels, in vented packs",
        Some("6.1") => "Sealed containers, gloves, ventilated rooms",
        Some("7") => "Shielded, licensed containers",
        Some("8") => "Lined or plastic containers, face shield and gloves",
        Some("9") => "Bunded, kept out of drains and water",
        _ => match state {
            MatterState::Gas => "Pressure cylinders",
            MatterState::Liquid | MatterState::Aqueous => "Drums, totes or tankers",
            _ => "Bags, drums or bulk",
        },
    }
}

/// A *runtime* calculated state of matter.
/// This is NOT stored in the database.
#[derive(Debug, Deserialize, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MatterState {
    Solid,
    Liquid,
    Gas,
    Plasma,
    Aqueous,
    SupercriticalFluid,
}

//
// THIS IS THE FIX:
// Moved StoichPoint here from reactions.rs to fix the path error.
//
/// Represents a point in the stoichiometric equation.
/// Uses "moles" as the coefficient, as specified in the GDD.
#[derive(Debug, Deserialize, Clone, PartialEq, Eq, Hash)]
pub struct StoichPoint {
    /// The ID of the substance being used/created.
    pub substance_id: u32,
    /// The stoichiometric coefficient (molar ratio).
    pub moles: u32,
}

#[cfg(test)]
mod tests {
    use super::article;

    #[test]
    fn articles_follow_the_sound() {
        for (w, a) in [
            ("Ice Bath", "an"),
            ("Electrolyzer", "an"),
            ("Autoclave", "an"),
            ("Fire", "a"),
            ("Mortar", "a"),
            ("Unit", "a"),
            ("hour", "an"),
            ("NMR tube", "an"),
            ("X-ray", "an"),
            ("UV lamp", "a"),
            ("one-pot", "a"),
        ] {
            assert_eq!(article(w), a, "{w}");
        }
    }
}
