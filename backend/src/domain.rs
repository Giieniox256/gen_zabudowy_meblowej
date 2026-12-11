use std::collections::{HashMap, HashSet};
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, de::Error as DeError};
use uuid::Uuid;

use crate::error::AppError;

const LEGACY_SCHEMA_VERSION: u8 = 1;
const CURRENT_SCHEMA_VERSION: u8 = 5;
const MIN_SEGMENT_MM: u32 = 100;
const MAX_BOXES: usize = 20;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Cabinet {
    pub schema_version: u8,
    #[serde(default = "default_material")]
    pub material: String,
    #[serde(default)]
    pub edge_overrides: HashMap<String, [Option<EdgeBanding>; 4]>,
    #[serde(default = "default_plinth_height")]
    pub plinth_height_mm: u32,
    #[serde(default)]
    pub left_filler_mm: Option<u32>,
    #[serde(default)]
    pub right_filler_mm: Option<u32>,
    #[serde(default)]
    pub top_filler_mm: Option<u32>,
    pub boxes: Vec<CabinetBox>,
}

impl<'de> Deserialize<'de> for Cabinet {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct RawCabinet {
            #[serde(default = "legacy_schema_version")]
            schema_version: u8,
            #[serde(default = "default_material")]
            material: String,
            #[serde(default)]
            edge_overrides: HashMap<String, [Option<EdgeBanding>; 4]>,
            #[serde(default = "default_plinth_height")]
            plinth_height_mm: u32,
            #[serde(default)]
            left_filler_mm: Option<u32>,
            #[serde(default)]
            right_filler_mm: Option<u32>,
            #[serde(default)]
            top_filler_mm: Option<u32>,
            #[serde(default)]
            boxes: Vec<CabinetBox>,
            #[serde(default)]
            width: Option<u32>,
            #[serde(default)]
            height: Option<u32>,
            #[serde(default)]
            depth: Option<u32>,
            #[serde(default)]
            panel_thickness: Option<u32>,
            #[serde(default)]
            front_gap: Option<u32>,
            #[serde(default)]
            root: Option<Segment>,
        }

        let raw = RawCabinet::deserialize(deserializer)?;
        let boxes = if raw.boxes.is_empty() {
            let width = raw.width.ok_or_else(|| DeError::missing_field("width"))?;
            let height = raw.height.ok_or_else(|| DeError::missing_field("height"))?;
            let depth = raw.depth.ok_or_else(|| DeError::missing_field("depth"))?;
            let panel_thickness = raw
                .panel_thickness
                .ok_or_else(|| DeError::missing_field("panelThickness"))?;
            let root = raw.root.ok_or_else(|| DeError::missing_field("root"))?;
            vec![CabinetBox {
                id: Uuid::new_v4(),
                name: "BOX 1".into(),
                width,
                height,
                depth,
                panel_thickness,
                front_gap: raw.front_gap.unwrap_or(2),
                stacked_on_box_id: None,
                carcass_join: CarcassJoin::default(),
                root,
            }]
        } else {
            raw.boxes
        };

        Ok(Self {
            schema_version: raw.schema_version,
            material: raw.material,
            edge_overrides: raw.edge_overrides,
            plinth_height_mm: raw.plinth_height_mm,
            left_filler_mm: raw.left_filler_mm,
            right_filler_mm: raw.right_filler_mm,
            top_filler_mm: raw.top_filler_mm,
            boxes,
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CabinetBox {
    pub id: Uuid,
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub depth: u32,
    pub panel_thickness: u32,
    pub front_gap: u32,
    #[serde(default)]
    pub stacked_on_box_id: Option<Uuid>,
    #[serde(default)]
    pub carcass_join: CarcassJoin,
    pub root: Segment,
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CarcassJoin {
    #[default]
    BetweenSides,
    OnTopOfSides,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "snake_case",
    rename_all_fields = "camelCase"
)]
pub enum Segment {
    Leaf {
        id: Uuid,
        content: Content,
        count: u8,
        front: bool,
        #[serde(default)]
        drawer_system: DrawerSystem,
        #[serde(default)]
        drawer_side_height: String,
        #[serde(default)]
        drawer_runner_length_mm: u32,
    },
    Split {
        id: Uuid,
        direction: Direction,
        #[serde(default)]
        measured_segment: MeasuredSegment,
        #[serde(default)]
        dimension_mm: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        ratio: Option<f64>,
        first: Box<Segment>,
        second: Box<Segment>,
    },
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum MeasuredSegment {
    #[default]
    First,
    Second,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Content {
    Empty,
    Shelves,
    Drawers,
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
pub enum DrawerSystem {
    #[serde(rename = "skrzyniowa")]
    #[default]
    Boxed,
    #[serde(rename = "blum")]
    Blum,
    #[serde(rename = "gtv")]
    Gtv,
    #[serde(rename = "rejs")]
    Rejs,
}

impl DrawerSystem {
    pub fn label(self) -> &'static str {
        match self {
            Self::Boxed => "skrzyniowa",
            Self::Blum => "Blum",
            Self::Gtv => "GTV",
            Self::Rejs => "Rejs",
        }
    }
}

impl fmt::Display for DrawerSystem {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.label())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DrawerSideProfile {
    pub code: &'static str,
    pub side_height_mm: u32,
    pub minimum_opening_mm: u32,
    pub back_height_mm: u32,
}

const BOXED_DRAWER_PROFILES: [DrawerSideProfile; 5] = [
    DrawerSideProfile {
        code: "H100",
        side_height_mm: 100,
        minimum_opening_mm: 100,
        back_height_mm: 100,
    },
    DrawerSideProfile {
        code: "H120",
        side_height_mm: 120,
        minimum_opening_mm: 120,
        back_height_mm: 120,
    },
    DrawerSideProfile {
        code: "H150",
        side_height_mm: 150,
        minimum_opening_mm: 150,
        back_height_mm: 150,
    },
    DrawerSideProfile {
        code: "H180",
        side_height_mm: 180,
        minimum_opening_mm: 180,
        back_height_mm: 180,
    },
    DrawerSideProfile {
        code: "H220",
        side_height_mm: 220,
        minimum_opening_mm: 220,
        back_height_mm: 220,
    },
];

const BLUM_DRAWER_PROFILES: [DrawerSideProfile; 4] = [
    DrawerSideProfile {
        code: "N",
        side_height_mm: 69,
        minimum_opening_mm: 83,
        back_height_mm: 39,
    },
    DrawerSideProfile {
        code: "M",
        side_height_mm: 84,
        minimum_opening_mm: 99,
        back_height_mm: 54,
    },
    DrawerSideProfile {
        code: "K",
        side_height_mm: 116,
        minimum_opening_mm: 131,
        back_height_mm: 84,
    },
    DrawerSideProfile {
        code: "D",
        side_height_mm: 204,
        minimum_opening_mm: 224,
        back_height_mm: 199,
    },
];

const GTV_DRAWER_PROFILES: [DrawerSideProfile; 4] = [
    DrawerSideProfile {
        code: "H84",
        side_height_mm: 84,
        minimum_opening_mm: 95,
        back_height_mm: 54,
    },
    DrawerSideProfile {
        code: "H116",
        side_height_mm: 116,
        minimum_opening_mm: 127,
        back_height_mm: 84,
    },
    DrawerSideProfile {
        code: "H167",
        side_height_mm: 167,
        minimum_opening_mm: 178,
        back_height_mm: 135,
    },
    DrawerSideProfile {
        code: "H199",
        side_height_mm: 199,
        minimum_opening_mm: 210,
        back_height_mm: 167,
    },
];

const REJS_DRAWER_PROFILES: [DrawerSideProfile; 4] = [
    DrawerSideProfile {
        code: "H86",
        side_height_mm: 86,
        minimum_opening_mm: 98,
        back_height_mm: 56,
    },
    DrawerSideProfile {
        code: "H118",
        side_height_mm: 118,
        minimum_opening_mm: 130,
        back_height_mm: 88,
    },
    DrawerSideProfile {
        code: "H167",
        side_height_mm: 167,
        minimum_opening_mm: 180,
        back_height_mm: 137,
    },
    DrawerSideProfile {
        code: "H199",
        side_height_mm: 199,
        minimum_opening_mm: 212,
        back_height_mm: 169,
    },
];

pub fn drawer_profiles(system: DrawerSystem) -> &'static [DrawerSideProfile] {
    match system {
        DrawerSystem::Boxed => &BOXED_DRAWER_PROFILES,
        DrawerSystem::Blum => &BLUM_DRAWER_PROFILES,
        DrawerSystem::Gtv => &GTV_DRAWER_PROFILES,
        DrawerSystem::Rejs => &REJS_DRAWER_PROFILES,
    }
}

pub fn find_drawer_profile(system: DrawerSystem, code: &str) -> Option<DrawerSideProfile> {
    drawer_profiles(system)
        .iter()
        .find(|profile| profile.code == code)
        .copied()
}

pub fn drawer_runner_lengths(system: DrawerSystem) -> &'static [u32] {
    match system {
        DrawerSystem::Boxed => &[250, 300, 350, 400, 450, 500, 550, 600],
        DrawerSystem::Blum => &[270, 300, 350, 400, 450, 500, 550, 600, 650],
        DrawerSystem::Gtv | DrawerSystem::Rejs => &[250, 300, 350, 400, 450, 500, 550],
    }
}

pub fn drawer_runner_clearance(system: DrawerSystem) -> u32 {
    match system {
        DrawerSystem::Boxed => 26,
        DrawerSystem::Blum | DrawerSystem::Gtv | DrawerSystem::Rejs => 24,
    }
}

pub fn drawer_bottom_width_reduction(system: DrawerSystem) -> u32 {
    match system {
        DrawerSystem::Boxed => 26,
        DrawerSystem::Blum | DrawerSystem::Gtv | DrawerSystem::Rejs => 75,
    }
}

pub fn drawer_back_width_reduction(system: DrawerSystem) -> u32 {
    match system {
        DrawerSystem::Boxed => 26,
        DrawerSystem::Blum => 87,
        DrawerSystem::Gtv | DrawerSystem::Rejs => 95,
    }
}

pub fn longest_fitting_runner(system: DrawerSystem, depth: u32, panel_thickness: u32) -> u32 {
    let internal_depth = depth.saturating_sub(panel_thickness.saturating_mul(2));
    let lengths = drawer_runner_lengths(system);
    for length in lengths.iter().rev() {
        if *length + drawer_runner_clearance(system) <= internal_depth {
            return *length;
        }
    }
    lengths[0]
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Direction {
    Vertical,
    Horizontal,
}

impl Cabinet {
    /// Convert legacy single-cabinet and ratio nodes into the multi-BOX model.
    pub fn migrate_legacy(&mut self) -> Result<(), AppError> {
        if self.schema_version > CURRENT_SCHEMA_VERSION {
            return Err(AppError::Validation(
                "Wersja schematu projektu nie jest obsługiwana.".into(),
            ));
        }
        if self.schema_version < CURRENT_SCHEMA_VERSION && self.boxes.len() == 1 {
            let root_id = match &self.boxes[0].root {
                Segment::Leaf { id, .. } | Segment::Split { id, .. } => *id,
            };
            // The legacy root UUID is stable across reads. Deriving the BOX ID
            // from it keeps GET/list responses deterministic until the project
            // is saved in the current schema.
            let box_id = Uuid::new_v5(&Uuid::NAMESPACE_OID, root_id.as_bytes());
            self.boxes[0].id = box_id;
            migrate_edge_overrides(self, box_id);
        }
        for box_segment in &mut self.boxes {
            let outer_panel = box_segment.panel_thickness.saturating_mul(2);
            let width = box_segment.width.saturating_sub(outer_panel);
            let height = box_segment.height.saturating_sub(outer_panel);
            migrate_segment(
                &mut box_segment.root,
                width,
                height,
                box_segment.panel_thickness,
            );
            if self.schema_version < CURRENT_SCHEMA_VERSION {
                migrate_drawer_defaults(
                    &mut box_segment.root,
                    box_segment.depth,
                    box_segment.panel_thickness,
                );
            }
        }
        self.schema_version = CURRENT_SCHEMA_VERSION;
        Ok(())
    }

    pub fn validate(&self) -> Result<(), AppError> {
        if self.boxes.is_empty() || self.boxes.len() > MAX_BOXES {
            return Err(AppError::Validation(
                "Zabudowa musi mieć od 1 do 20 modułów BOX.".into(),
            ));
        }
        if self.material.trim().is_empty()
            || self.material.chars().count() > 100
            || self.edge_overrides.len() > 10_000
        {
            return Err(AppError::Validation(
                "Materiał lub lista ustawień oklein jest nieprawidłowa.".into(),
            ));
        }
        if !(40..=300).contains(&self.plinth_height_mm) {
            return Err(AppError::Validation(
                "Wysokość cokołu musi wynosić od 40 do 300 mm.".into(),
            ));
        }
        for filler in [
            self.left_filler_mm,
            self.right_filler_mm,
            self.top_filler_mm,
        ]
        .into_iter()
        .flatten()
        {
            if !(18..=400).contains(&filler) {
                return Err(AppError::Validation(
                    "Wymiar blendy musi wynosić od 18 do 400 mm.".into(),
                ));
            }
        }
        if self
            .edge_overrides
            .values()
            .flatten()
            .flatten()
            .any(|edge| {
                edge.code.trim().is_empty()
                    || edge.code.chars().count() > 32
                    || edge.thickness_mm == 0
                    || edge.thickness_mm > 5
            })
        {
            return Err(AppError::Validation(
                "Parametry materiału lub okleiny są nieprawidłowe.".into(),
            ));
        }

        let mut ids = HashSet::new();
        let known_ids: HashSet<Uuid> = self.boxes.iter().map(|b| b.id).collect();
        for box_segment in &self.boxes {
            if !ids.insert(box_segment.id) {
                return Err(AppError::Validation(
                    "Identyfikatory modułów muszą być unikalne.".into(),
                ));
            }
            if box_segment.name.trim().is_empty() || box_segment.name.chars().count() > 100 {
                return Err(AppError::Validation(
                    "Nazwa modułu musi mieć od 1 do 100 znaków.".into(),
                ));
            }
            if !(300..=6000).contains(&box_segment.width)
                || !(300..=4000).contains(&box_segment.height)
                || !(200..=1200).contains(&box_segment.depth)
                || !(12..=40).contains(&box_segment.panel_thickness)
                || box_segment.front_gap > 20
            {
                return Err(AppError::Validation(
                    "Wymiary modułu muszą mieścić się w dozwolonych zakresach.".into(),
                ));
            }
            if let Some(base_id) = box_segment.stacked_on_box_id {
                if base_id == box_segment.id || !known_ids.contains(&base_id) {
                    return Err(AppError::Validation(
                        "BOX nadstawki musi wskazywać istniejący BOX stojący niżej.".into(),
                    ));
                }
                let base = self.boxes.iter().find(|b| b.id == base_id).unwrap();
                if box_segment.depth != base.depth {
                    return Err(AppError::Validation(
                        "BOX nadstawki musi mieć taką samą głębokość jak BOX pod spodem.".into(),
                    ));
                }
            }
            validate_segment(
                &box_segment.root,
                box_segment
                    .width
                    .saturating_sub(2 * box_segment.panel_thickness),
                box_segment
                    .height
                    .saturating_sub(2 * box_segment.panel_thickness),
                box_segment.panel_thickness,
                box_segment.depth,
                0,
                &mut ids,
            )?;
        }
        compute_placements(&self.boxes)?;
        Ok(())
    }
}

fn default_material() -> String {
    "Płyta meblowa".into()
}

fn default_plinth_height() -> u32 {
    100
}

fn migrate_drawer_defaults(segment: &mut Segment, box_depth: u32, box_panel_thickness: u32) {
    let Segment::Leaf {
        drawer_system,
        drawer_side_height,
        drawer_runner_length_mm,
        ..
    } = segment
    else {
        let Segment::Split { first, second, .. } = segment else {
            return;
        };
        migrate_drawer_defaults(first, box_depth, box_panel_thickness);
        migrate_drawer_defaults(second, box_depth, box_panel_thickness);
        return;
    };
    if find_drawer_profile(*drawer_system, drawer_side_height).is_none() {
        *drawer_side_height = drawer_profiles(*drawer_system)[0].code.into();
    }
    if !drawer_runner_lengths(*drawer_system).contains(drawer_runner_length_mm) {
        *drawer_runner_length_mm =
            longest_fitting_runner(*drawer_system, box_depth, box_panel_thickness);
    }
}

fn legacy_schema_version() -> u8 {
    LEGACY_SCHEMA_VERSION
}

fn migrate_edge_overrides(cabinet: &mut Cabinet, box_id: Uuid) {
    let mut overrides = std::mem::take(&mut cabinet.edge_overrides);
    for old_id in ["left-side", "right-side", "top", "bottom"] {
        if let Some(edges) = overrides.remove(old_id) {
            overrides.insert(format!("{box_id}-{old_id}"), edges);
        }
    }
    if let Some(box_segment) = cabinet.boxes.first() {
        migrate_segment_edge_keys(&box_segment.root, box_id, &mut overrides);
    }
    cabinet.edge_overrides = overrides;
}

fn migrate_segment_edge_keys(
    segment: &Segment,
    box_id: Uuid,
    overrides: &mut HashMap<String, [Option<EdgeBanding>; 4]>,
) {
    match segment {
        Segment::Leaf {
            id,
            content,
            count,
            front,
            ..
        } => {
            if *count > 0 && *content == Content::Shelves {
                for index in 0..*count {
                    let old_id = format!("shelf-{id}-{index}");
                    if let Some(edges) = overrides.remove(&old_id) {
                        overrides.insert(format!("{box_id}-{old_id}"), edges);
                    }
                }
            }
            if *count > 0 && *content == Content::Drawers {
                for index in 0..*count {
                    for part in ["front", "side", "back", "bottom"] {
                        let old_id = format!("drawer-{id}-{index}-{part}");
                        if let Some(edges) = overrides.remove(&old_id) {
                            overrides.insert(format!("{box_id}-{old_id}"), edges);
                        }
                    }
                }
            }
            if *front {
                let old_id = format!("front-{id}");
                if let Some(edges) = overrides.remove(&old_id) {
                    overrides.insert(format!("{box_id}-{old_id}"), edges);
                }
            }
        }
        Segment::Split {
            id, first, second, ..
        } => {
            let old_id = format!("divider-{id}");
            if let Some(edges) = overrides.remove(&old_id) {
                overrides.insert(format!("{box_id}-{old_id}"), edges);
            }
            migrate_segment_edge_keys(first, box_id, overrides);
            migrate_segment_edge_keys(second, box_id, overrides);
        }
    }
}

fn migrate_segment(segment: &mut Segment, width: u32, height: u32, thickness: u32) {
    let Segment::Split {
        direction,
        measured_segment,
        dimension_mm,
        ratio,
        first,
        second,
        ..
    } = segment
    else {
        return;
    };
    let usable = match direction {
        Direction::Vertical => width.saturating_sub(thickness),
        Direction::Horizontal => height.saturating_sub(thickness),
    };
    if *dimension_mm == 0 {
        if let Some(old_ratio) = ratio.take().filter(|value| value.is_finite()) {
            *dimension_mm = (f64::from(usable) * old_ratio).round() as u32;
            *measured_segment = MeasuredSegment::First;
        }
    } else {
        *ratio = None;
    }
    let first_size = if *measured_segment == MeasuredSegment::First {
        *dimension_mm
    } else {
        usable.saturating_sub(*dimension_mm)
    };
    let second_size = usable.saturating_sub(first_size);
    match direction {
        Direction::Vertical => {
            migrate_segment(first, first_size, height, thickness);
            migrate_segment(second, second_size, height, thickness);
        }
        Direction::Horizontal => {
            migrate_segment(first, width, first_size, thickness);
            migrate_segment(second, width, second_size, thickness);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn validate_drawer_segment(
    system: DrawerSystem,
    side_height: &str,
    runner_length: u32,
    count: u8,
    width: u32,
    height: u32,
    cabinet_depth: u32,
    panel_thickness: u32,
) -> Result<(), AppError> {
    let profile = find_drawer_profile(system, side_height)
        .ok_or_else(|| AppError::Validation("Nieznana wysokość boku systemowego.".into()))?;
    if !drawer_runner_lengths(system).contains(&runner_length) {
        return Err(AppError::Validation(
            "Nieznana długość prowadnicy szuflady.".into(),
        ));
    }
    let row_height = height / u32::from(count);
    if row_height < profile.minimum_opening_mm {
        return Err(AppError::Validation(
            "Wybrana wysokość boku szuflady nie mieści się w segmencie.".into(),
        ));
    }
    let internal_depth = cabinet_depth.saturating_sub(panel_thickness.saturating_mul(2));
    if runner_length + drawer_runner_clearance(system) > internal_depth {
        return Err(AppError::Validation(
            "Wybrana prowadnica szuflady nie mieści się w głębokości BOX-a.".into(),
        ));
    }
    if system == DrawerSystem::Boxed {
        let inner_width = width
            .saturating_sub(drawer_bottom_width_reduction(system))
            .saturating_sub(panel_thickness.saturating_mul(2));
        let inner_depth = runner_length.saturating_sub(panel_thickness.saturating_mul(2));
        if inner_width < MIN_SEGMENT_MM || inner_depth < MIN_SEGMENT_MM {
            return Err(AppError::Validation(
                "Szuflada skrzyniowa nie mieści się w segmencie.".into(),
            ));
        }
        return Ok(());
    }
    if width.saturating_sub(drawer_bottom_width_reduction(system)) < MIN_SEGMENT_MM
        || width.saturating_sub(drawer_back_width_reduction(system)) < MIN_SEGMENT_MM
    {
        return Err(AppError::Validation(
            "Dno lub tył szuflady systemowej nie mieści się w segmencie.".into(),
        ));
    }
    Ok(())
}

fn validate_segment(
    segment: &Segment,
    width: u32,
    height: u32,
    panel_thickness: u32,
    cabinet_depth: u32,
    depth: usize,
    ids: &mut HashSet<Uuid>,
) -> Result<(), AppError> {
    if depth > 16 {
        return Err(AppError::Validation(
            "Podział jest zbyt zagnieżdżony.".into(),
        ));
    }
    let id = match segment {
        Segment::Leaf { id, .. } | Segment::Split { id, .. } => id,
    };
    if !ids.insert(*id) {
        return Err(AppError::Validation(
            "Identyfikatory segmentów muszą być unikalne.".into(),
        ));
    }
    match segment {
        Segment::Leaf { count, .. } if *count > 20 => Err(AppError::Validation(
            "Liczba półek lub szuflad nie może przekraczać 20.".into(),
        )),
        Segment::Leaf {
            content: Content::Drawers,
            count,
            drawer_system,
            drawer_side_height,
            drawer_runner_length_mm,
            ..
        } if *count > 0 => validate_drawer_segment(
            *drawer_system,
            drawer_side_height,
            *drawer_runner_length_mm,
            *count,
            width,
            height,
            cabinet_depth,
            panel_thickness,
        ),
        Segment::Leaf {
            content: Content::Shelves,
            count,
            ..
        } if *count > 0
            && height
                < u32::from(*count)
                    .saturating_mul(panel_thickness)
                    .saturating_add(u32::from(*count + 1).saturating_mul(MIN_SEGMENT_MM)) =>
        {
            Err(AppError::Validation(
                "Półki nie mieszczą się z minimalnymi odstępami w segmencie.".into(),
            ))
        }
        Segment::Leaf { .. } if width < MIN_SEGMENT_MM || height < MIN_SEGMENT_MM => {
            Err(AppError::Validation("Segment jest zbyt mały.".into()))
        }
        Segment::Leaf { .. } => Ok(()),
        Segment::Split {
            direction,
            measured_segment,
            dimension_mm,
            first,
            second,
            ..
        } => {
            let usable = match direction {
                Direction::Vertical => width.checked_sub(panel_thickness),
                Direction::Horizontal => height.checked_sub(panel_thickness),
            }
            .ok_or_else(|| {
                AppError::Validation("Podział jest większy niż dostępna przestrzeń.".into())
            })?;
            let other = usable.checked_sub(*dimension_mm).ok_or_else(|| {
                AppError::Validation("Wymiar podziału przekracza dostępną przestrzeń.".into())
            })?;
            if *dimension_mm < MIN_SEGMENT_MM || other < MIN_SEGMENT_MM {
                return Err(AppError::Validation(
                    "Podział pozostawiłby zbyt mały segment.".into(),
                ));
            }
            let (first_size, second_size) = match measured_segment {
                MeasuredSegment::First => (*dimension_mm, other),
                MeasuredSegment::Second => (other, *dimension_mm),
            };
            match direction {
                Direction::Vertical => {
                    validate_segment(
                        first,
                        first_size,
                        height,
                        panel_thickness,
                        cabinet_depth,
                        depth + 1,
                        ids,
                    )?;
                    validate_segment(
                        second,
                        second_size,
                        height,
                        panel_thickness,
                        cabinet_depth,
                        depth + 1,
                        ids,
                    )
                }
                Direction::Horizontal => {
                    validate_segment(
                        first,
                        width,
                        first_size,
                        panel_thickness,
                        cabinet_depth,
                        depth + 1,
                        ids,
                    )?;
                    validate_segment(
                        second,
                        width,
                        second_size,
                        panel_thickness,
                        cabinet_depth,
                        depth + 1,
                        ids,
                    )
                }
            }
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModuleMetadata {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub default_content: Content,
    pub parameters: Vec<ModuleParameterSchema>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModuleParameterSchema {
    pub id: &'static str,
    pub label: &'static str,
    pub min: u32,
    pub max: u32,
    pub default: u32,
}

fn common_module_parameters() -> Vec<ModuleParameterSchema> {
    vec![
        ModuleParameterSchema {
            id: "width",
            label: "Szerokość (mm)",
            min: 300,
            max: 6000,
            default: 2000,
        },
        ModuleParameterSchema {
            id: "height",
            label: "Wysokość (mm)",
            min: 300,
            max: 4000,
            default: 2400,
        },
        ModuleParameterSchema {
            id: "depth",
            label: "Głębokość (mm)",
            min: 200,
            max: 1200,
            default: 600,
        },
        ModuleParameterSchema {
            id: "panelThickness",
            label: "Grubość płyty (mm)",
            min: 12,
            max: 40,
            default: 18,
        },
        ModuleParameterSchema {
            id: "frontGap",
            label: "Odstęp frontu (mm)",
            min: 0,
            max: 20,
            default: 2,
        },
    ]
}

pub fn modules() -> Vec<ModuleMetadata> {
    vec![
        ModuleMetadata {
            id: "open-shelves",
            name: "Szafa otwarta z półkami",
            description: "Otwarty korpus z równomiernie rozmieszczonymi półkami.",
            default_content: Content::Shelves,
            parameters: {
                let mut parameters = common_module_parameters();
                parameters.push(ModuleParameterSchema {
                    id: "shelfCount",
                    label: "Liczba półek",
                    min: 0,
                    max: 20,
                    default: 3,
                });
                parameters
            },
        },
        ModuleMetadata {
            id: "with-fronts",
            name: "Szafa z frontami",
            description: "Pojedynczy segment z frontem i półkami.",
            default_content: Content::Shelves,
            parameters: {
                let mut parameters = common_module_parameters();
                parameters.push(ModuleParameterSchema {
                    id: "shelfCount",
                    label: "Liczba półek",
                    min: 0,
                    max: 20,
                    default: 3,
                });
                parameters
            },
        },
        ModuleMetadata {
            id: "drawers",
            name: "Szafa z szufladami",
            description: "Pojedynczy segment z równomiernie rozmieszczonymi szufladami.",
            default_content: Content::Drawers,
            parameters: {
                let mut parameters = common_module_parameters();
                parameters.push(ModuleParameterSchema {
                    id: "drawerCount",
                    label: "Liczba szuflad",
                    min: 0,
                    max: 20,
                    default: 3,
                });
                parameters
            },
        },
        ModuleMetadata {
            id: "mixed",
            name: "Półki i szuflady",
            description: "Dwa segmenty: półki po lewej i szuflady po prawej.",
            default_content: Content::Shelves,
            parameters: {
                let mut parameters = common_module_parameters();
                parameters.push(ModuleParameterSchema {
                    id: "shelfCount",
                    label: "Liczba półek",
                    min: 0,
                    max: 20,
                    default: 3,
                });
                parameters.push(ModuleParameterSchema {
                    id: "drawerCount",
                    label: "Liczba szuflad",
                    min: 0,
                    max: 20,
                    default: 3,
                });
                parameters
            },
        },
        ModuleMetadata {
            id: "custom",
            name: "Pusty BOX",
            description: "Korpus z czterech płyt zewnętrznych do ręcznej konfiguracji.",
            default_content: Content::Empty,
            parameters: common_module_parameters(),
        },
    ]
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModuleParameters {
    pub width: u32,
    pub height: u32,
    pub depth: u32,
    #[serde(default = "default_panel_thickness")]
    pub panel_thickness: u32,
    #[serde(default = "default_front_gap")]
    pub front_gap: u32,
    #[serde(default = "default_item_count")]
    pub shelf_count: u8,
    #[serde(default = "default_item_count")]
    pub drawer_count: u8,
}

fn default_panel_thickness() -> u32 {
    18
}
fn default_front_gap() -> u32 {
    2
}
fn default_item_count() -> u8 {
    3
}

pub fn generate_module(module_id: &str, params: ModuleParameters) -> Result<Cabinet, AppError> {
    let leaf = |content, count, front| Segment::Leaf {
        id: Uuid::new_v4(),
        content,
        count,
        front,
        drawer_system: DrawerSystem::Boxed,
        drawer_side_height: BOXED_DRAWER_PROFILES[0].code.into(),
        drawer_runner_length_mm: longest_fitting_runner(
            DrawerSystem::Boxed,
            params.depth,
            params.panel_thickness,
        ),
    };
    let root = match module_id {
        "open-shelves" => leaf(Content::Shelves, params.shelf_count, false),
        "with-fronts" => leaf(Content::Shelves, params.shelf_count, true),
        "drawers" => leaf(Content::Drawers, params.drawer_count, false),
        "mixed" => Segment::Split {
            id: Uuid::new_v4(),
            direction: Direction::Vertical,
            measured_segment: MeasuredSegment::First,
            dimension_mm: params
                .width
                .saturating_sub(params.panel_thickness.saturating_mul(2))
                .saturating_sub(params.panel_thickness)
                / 2,
            ratio: None,
            first: Box::new(leaf(Content::Shelves, params.shelf_count, false)),
            second: Box::new(leaf(Content::Drawers, params.drawer_count, false)),
        },
        "custom" => leaf(Content::Empty, 0, false),
        _ => {
            return Err(AppError::Validation(
                "Nie znaleziono wybranego modułu.".into(),
            ));
        }
    };
    let cabinet = Cabinet {
        schema_version: CURRENT_SCHEMA_VERSION,
        material: default_material(),
        edge_overrides: HashMap::new(),
        plinth_height_mm: default_plinth_height(),
        left_filler_mm: None,
        right_filler_mm: None,
        top_filler_mm: None,
        boxes: vec![CabinetBox {
            id: Uuid::new_v4(),
            name: "BOX 1".into(),
            width: params.width,
            height: params.height,
            depth: params.depth,
            panel_thickness: params.panel_thickness,
            front_gap: params.front_gap,
            stacked_on_box_id: None,
            carcass_join: CarcassJoin::default(),
            root,
        }],
    };
    cabinet.validate()?;
    Ok(cabinet)
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CutListItem {
    pub id: String,
    pub member_ids: Vec<String>,
    pub name: String,
    pub source_segment: String,
    pub category: String,
    pub length_mm: u32,
    pub width_mm: u32,
    pub substrate_length_mm: u32,
    pub substrate_width_mm: u32,
    pub thickness_mm: u32,
    pub material: String,
    pub quantity: u32,
    pub grain_direction: String,
    pub edges: [Option<EdgeBanding>; 4],
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub struct EdgeBanding {
    pub code: String,
    pub thickness_mm: u32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EdgeSummary {
    pub code: String,
    pub thickness_mm: u32,
    pub length_m: f64,
    pub edge_count: u32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CutList {
    pub items: Vec<CutListItem>,
    pub edge_summary: Vec<EdgeSummary>,
    pub total_area_m2: f64,
    pub total_items: u32,
}

type CutListGroupKey = (
    String,
    String,
    String,
    u32,
    u32,
    u32,
    u32,
    u32,
    String,
    String,
    [Option<EdgeBanding>; 4],
);

/// Dimensions are finished dimensions; edges use the order front, back, left, right.
pub fn generate_cut_list(cabinet: &Cabinet) -> CutList {
    let mut items = Vec::new();
    generate_finish_cut_list(&mut items, cabinet);
    for box_segment in &cabinet.boxes {
        generate_box_cut_list(&mut items, box_segment, cabinet.plinth_height_mm);
    }
    for item in &mut items {
        item.material = cabinet.material.clone();
        if let Some(edges) = cabinet.edge_overrides.get(&item.id) {
            item.edges = edges.clone();
        }
        let length_edge_allowance = item.edges[0]
            .as_ref()
            .map_or(0, |edge| edge.thickness_mm)
            .saturating_add(item.edges[1].as_ref().map_or(0, |edge| edge.thickness_mm));
        let width_edge_allowance = item.edges[2]
            .as_ref()
            .map_or(0, |edge| edge.thickness_mm)
            .saturating_add(item.edges[3].as_ref().map_or(0, |edge| edge.thickness_mm));
        item.substrate_length_mm = item.length_mm.saturating_sub(length_edge_allowance);
        item.substrate_width_mm = item.width_mm.saturating_sub(width_edge_allowance);
    }
    let mut grouped: HashMap<CutListGroupKey, CutListItem> = HashMap::new();
    for item in items {
        let key = (
            item.category.clone(),
            item.source_segment.clone(),
            item.name.clone(),
            item.length_mm,
            item.width_mm,
            item.substrate_length_mm,
            item.substrate_width_mm,
            item.thickness_mm,
            item.material.clone(),
            item.grain_direction.clone(),
            item.edges.clone(),
        );
        if let Some(existing) = grouped.get_mut(&key) {
            existing.quantity += item.quantity;
            existing.member_ids.extend(item.member_ids);
        } else {
            grouped.insert(key, item);
        }
    }
    let mut items = grouped.into_values().collect::<Vec<_>>();
    items.sort_by(|left, right| {
        left.category
            .cmp(&right.category)
            .then_with(|| left.name.cmp(&right.name))
            .then_with(|| left.source_segment.cmp(&right.source_segment))
            .then_with(|| left.length_mm.cmp(&right.length_mm))
            .then_with(|| left.width_mm.cmp(&right.width_mm))
            .then_with(|| left.id.cmp(&right.id))
    });
    let mut edges: HashMap<(String, u32), (u64, u32)> = HashMap::new();
    let mut total_area = 0u64;
    let mut total_items = 0;
    for item in &items {
        total_area += u64::from(item.substrate_length_mm)
            * u64::from(item.substrate_width_mm)
            * u64::from(item.quantity);
        total_items += item.quantity;
        for (index, edge) in item.edges.iter().enumerate() {
            if let Some(edge) = edge {
                let edge_length = if index < 2 {
                    item.length_mm
                } else {
                    item.width_mm
                };
                let summary = edges
                    .entry((edge.code.clone(), edge.thickness_mm))
                    .or_default();
                summary.0 += u64::from(edge_length) * u64::from(item.quantity);
                summary.1 += item.quantity;
            }
        }
    }
    let mut edge_summary: Vec<EdgeSummary> = edges
        .into_iter()
        .map(
            |((code, thickness_mm), (length_mm, edge_count))| EdgeSummary {
                code,
                thickness_mm,
                length_m: length_mm as f64 / 1000.0,
                edge_count,
            },
        )
        .collect();
    edge_summary.sort_by(|left, right| {
        left.code
            .cmp(&right.code)
            .then_with(|| left.thickness_mm.cmp(&right.thickness_mm))
    });
    CutList {
        items,
        edge_summary,
        total_area_m2: total_area as f64 / 1_000_000.0,
        total_items,
    }
}

#[derive(Debug, Clone, Copy)]
#[allow(dead_code)]
struct BoxPlacement {
    id: Uuid,
    x: u32,
    y: u32,
    width: u32,
    height: u32,
}

fn compute_placements(boxes: &[CabinetBox]) -> Result<Vec<BoxPlacement>, AppError> {
    // bottom-based: y_bottom = 0 at floor
    let mut bottom: HashMap<Uuid, (u32, u32, u32, u32)> = HashMap::new(); // x, y_bottom, w, h
    let mut cursor: u32 = 0;
    for b in boxes {
        if b.stacked_on_box_id.is_none() {
            bottom.insert(b.id, (cursor, 0, b.width, b.height));
            cursor = cursor.saturating_add(b.width);
        }
    }
    let floor_width = cursor;

    let mut remaining: Vec<&CabinetBox> = boxes
        .iter()
        .filter(|b| b.stacked_on_box_id.is_some())
        .collect();
    let mut progress = true;
    while !remaining.is_empty() && progress {
        progress = false;
        let mut next: Vec<&CabinetBox> = Vec::new();
        for b in remaining {
            let base_id = b.stacked_on_box_id.unwrap();
            if let Some(&(base_x, base_y_bottom, _bw, base_h)) = bottom.get(&base_id) {
                let y_bottom = base_y_bottom + base_h;
                // left edge aligned to base; width can span further to the right
                if base_x.saturating_add(b.width) > floor_width {
                    return Err(AppError::Validation(
                        "BOX nadstawki nie może wystawać poza szerokość zabudowy.".into(),
                    ));
                }
                bottom.insert(b.id, (base_x, y_bottom, b.width, b.height));
                progress = true;
            } else {
                next.push(b);
            }
        }
        remaining = next;
    }
    if !remaining.is_empty() {
        return Err(AppError::Validation(
            "BOX nadstawki musi wskazywać istniejący BOX stojący niżej.".into(),
        ));
    }

    let max_h = bottom
        .values()
        .map(|(_, yb, _, h)| *yb + *h)
        .max()
        .unwrap_or(0);

    let mut result: Vec<BoxPlacement> = Vec::with_capacity(boxes.len());
    for b in boxes {
        if let Some(&(x, y_bottom, w, h)) = bottom.get(&b.id) {
            let y_top = max_h.saturating_sub(y_bottom + h);
            result.push(BoxPlacement {
                id: b.id,
                x,
                y: y_top,
                width: w,
                height: h,
            });
        }
    }

    // overlap check
    for i in 0..result.len() {
        for j in (i + 1)..result.len() {
            let a = result[i];
            let c = result[j];
            let overlap_x = a.x < c.x + c.width && c.x < a.x + a.width;
            let overlap_y = a.y < c.y + c.height && c.y < a.y + a.height;
            if overlap_x && overlap_y {
                return Err(AppError::Validation(
                    "Moduły BOX nie mogą na siebie nachodzić.".into(),
                ));
            }
        }
    }

    // support check: every stacked box must be fully supported underneath
    for b in boxes {
        if b.stacked_on_box_id.is_some() {
            let &(x, y_bottom, w, _h) = bottom.get(&b.id).unwrap();
            // collect supporting intervals at level y_bottom
            let mut support: Vec<(u32, u32)> = bottom
                .iter()
                .filter(|(id, (_, yb, _, hh))| **id != b.id && *yb + *hh == y_bottom)
                .map(|(_, (sx, _, sw, _))| (*sx, *sx + *sw))
                .collect();
            support.sort_by_key(|(s, _)| *s);
            // merge intervals
            let mut merged: Vec<(u32, u32)> = Vec::new();
            for (s, e) in support {
                match merged.last_mut() {
                    Some(last) if s <= last.1 => {
                        last.1 = last.1.max(e);
                    }
                    _ => merged.push((s, e)),
                }
            }
            let covered = merged.iter().any(|(s, e)| *s <= x && *e >= x + w);
            if !covered {
                return Err(AppError::Validation(
                    "BOX nadstawki musi być w całości podparty BOX-ami poniżej (sprawdź szerokość i wysokości pod spodem).".into(),
                ));
            }
        }
    }

    Ok(result)
}

fn generate_finish_cut_list(items: &mut Vec<CutListItem>, cabinet: &Cabinet) {
    let placements = compute_placements(&cabinet.boxes).unwrap_or_default();
    let body_width = placements.iter().map(|p| p.x + p.width).max().unwrap_or(0);
    let body_height = placements.iter().map(|p| p.y + p.height).max().unwrap_or(0);
    let total_height = body_height
        .saturating_add(cabinet.plinth_height_mm)
        .saturating_add(cabinet.top_filler_mm.unwrap_or(0));
    let max_depth = cabinet
        .boxes
        .iter()
        .map(|box_segment| box_segment.depth)
        .max()
        .unwrap_or(0);
    let source = "zabudowa · cokół i blendy";
    for (name, id, length, width, enabled) in [
        (
            "Blenda lewa",
            "filler-left",
            total_height,
            max_depth,
            cabinet.left_filler_mm,
        ),
        (
            "Blenda prawa",
            "filler-right",
            total_height,
            max_depth,
            cabinet.right_filler_mm,
        ),
        (
            "Blenda górna",
            "filler-top",
            body_width,
            max_depth,
            cabinet.top_filler_mm,
        ),
    ] {
        if enabled.is_some() {
            add_item(
                items,
                PartSpec {
                    id: id.into(),
                    name: name.into(),
                    category: "filler".into(),
                    source_segment: source.into(),
                    length_mm: length,
                    width_mm: width,
                    thickness_mm: cabinet
                        .boxes
                        .first()
                        .map(|box_segment| box_segment.panel_thickness)
                        .unwrap_or(18),
                    quantity: 1,
                    edges: [Some(default_edge()), None, None, None],
                },
            );
        }
    }
}

fn generate_box_cut_list(
    items: &mut Vec<CutListItem>,
    box_segment: &CabinetBox,
    plinth_height_mm: u32,
) {
    let thickness = box_segment.panel_thickness;
    let (side_length, stretcher_length) = match box_segment.carcass_join {
        CarcassJoin::BetweenSides => (
            box_segment.height,
            box_segment.width.saturating_sub(2 * thickness),
        ),
        CarcassJoin::OnTopOfSides => (
            box_segment.height.saturating_sub(2 * thickness),
            box_segment.width,
        ),
    };
    let inside_width = box_segment.width.saturating_sub(2 * thickness);
    let inside_height = box_segment.height.saturating_sub(2 * thickness);
    let source = format!("{} · korpus · {}", box_segment.name, box_segment.id);
    add_item(
        items,
        PartSpec {
            id: format!("{}-left-side", box_segment.id),
            name: "Bok lewy".into(),
            category: "carcass".into(),
            source_segment: source.clone(),
            length_mm: side_length,
            width_mm: box_segment.depth,
            thickness_mm: thickness,
            quantity: 1,
            edges: [Some(default_edge()), None, None, None],
        },
    );
    add_item(
        items,
        PartSpec {
            id: format!("{}-right-side", box_segment.id),
            name: "Bok prawy".into(),
            category: "carcass".into(),
            source_segment: source.clone(),
            length_mm: side_length,
            width_mm: box_segment.depth,
            thickness_mm: thickness,
            quantity: 1,
            edges: [Some(default_edge()), None, None, None],
        },
    );
    add_item(
        items,
        PartSpec {
            id: format!("{}-top", box_segment.id),
            name: "Wieniec górny".into(),
            category: "carcass".into(),
            source_segment: source.clone(),
            length_mm: stretcher_length,
            width_mm: box_segment.depth,
            thickness_mm: thickness,
            quantity: 1,
            edges: [Some(default_edge()), None, None, None],
        },
    );
    add_item(
        items,
        PartSpec {
            id: format!("{}-bottom", box_segment.id),
            name: "Wieniec dolny".into(),
            category: "carcass".into(),
            source_segment: source,
            length_mm: stretcher_length,
            width_mm: box_segment.depth,
            thickness_mm: thickness,
            quantity: 1,
            edges: [Some(default_edge()), None, None, None],
        },
    );
    // plinth only for floor-standing boxes
    if box_segment.stacked_on_box_id.is_none() {
        for (name, part) in [("Cokół przedni", "front"), ("Cokół tylny", "back")] {
            add_item(
                items,
                PartSpec {
                    id: format!("{}-plinth-{part}", box_segment.id),
                    name: name.into(),
                    category: "plinth".into(),
                    source_segment: format!("{} · cokół · {}", box_segment.name, box_segment.id),
                    length_mm: box_segment.width,
                    width_mm: plinth_height_mm,
                    thickness_mm: thickness,
                    quantity: 1,
                    edges: [Some(default_edge()), None, None, None],
                },
            );
        }
    }
    visit_inner(
        items,
        box_segment,
        &box_segment.root,
        inside_width,
        inside_height,
    );
}

fn default_edge() -> EdgeBanding {
    EdgeBanding {
        code: "ABS".into(),
        thickness_mm: 1,
    }
}

fn default_front_edges() -> [Option<EdgeBanding>; 4] {
    std::array::from_fn(|_| Some(default_edge()))
}

struct PartSpec {
    id: String,
    name: String,
    category: String,
    source_segment: String,
    length_mm: u32,
    width_mm: u32,
    thickness_mm: u32,
    quantity: u32,
    edges: [Option<EdgeBanding>; 4],
}

fn add_item(items: &mut Vec<CutListItem>, spec: PartSpec) {
    let id = spec.id;
    items.push(CutListItem {
        id: id.clone(),
        member_ids: vec![id],
        name: spec.name,
        source_segment: spec.source_segment,
        category: spec.category,
        length_mm: spec.length_mm,
        width_mm: spec.width_mm,
        substrate_length_mm: spec.length_mm,
        substrate_width_mm: spec.width_mm,
        thickness_mm: spec.thickness_mm,
        material: default_material(),
        quantity: spec.quantity,
        grain_direction: "length".into(),
        edges: spec.edges,
    });
}

fn visit_inner(
    items: &mut Vec<CutListItem>,
    box_segment: &CabinetBox,
    segment: &Segment,
    width: u32,
    height: u32,
) {
    match segment {
        Segment::Leaf {
            id,
            content,
            count,
            front,
            drawer_system,
            drawer_side_height,
            drawer_runner_length_mm,
        } => {
            let source = format!("{} · {} · {}", box_segment.name, id, box_segment.id);
            if *count > 0 && *content == Content::Shelves {
                for index in 0..*count {
                    add_item(
                        items,
                        PartSpec {
                            id: format!("{}-shelf-{id}-{index}", box_segment.id),
                            name: "Półka".into(),
                            category: "shelf".into(),
                            source_segment: source.clone(),
                            length_mm: width,
                            width_mm: box_segment
                                .depth
                                .saturating_sub(box_segment.panel_thickness),
                            thickness_mm: box_segment.panel_thickness,
                            quantity: 1,
                            edges: [Some(default_edge()), None, None, None],
                        },
                    );
                }
            }
            if *count > 0 && *content == Content::Drawers {
                let profile = find_drawer_profile(*drawer_system, drawer_side_height)
                    .unwrap_or_else(|| drawer_profiles(*drawer_system)[0]);
                let drawer_height = height / u32::from(*count);
                let board = box_segment.panel_thickness;
                let runner = *drawer_runner_length_mm;
                let front_width = width.saturating_sub(box_segment.front_gap.saturating_mul(2));
                let front_height =
                    drawer_height.saturating_sub(box_segment.front_gap.saturating_mul(2));
                let system_suffix = format!(" ({drawer_system} {}, NL {runner})", profile.code);
                let bottom_width = if *drawer_system == DrawerSystem::Boxed {
                    width
                        .saturating_sub(drawer_bottom_width_reduction(*drawer_system))
                        .saturating_sub(board.saturating_mul(2))
                } else {
                    width.saturating_sub(drawer_bottom_width_reduction(*drawer_system))
                };
                let bottom_depth = if *drawer_system == DrawerSystem::Boxed {
                    runner.saturating_sub(board.saturating_mul(2))
                } else {
                    runner.saturating_sub(24)
                };
                let back_width = if *drawer_system == DrawerSystem::Boxed {
                    width
                        .saturating_sub(drawer_back_width_reduction(*drawer_system))
                        .saturating_sub(board.saturating_mul(2))
                } else {
                    width.saturating_sub(drawer_back_width_reduction(*drawer_system))
                };
                let back_height = profile.back_height_mm;
                for index in 0..*count {
                    let drawer_id = format!("{}-drawer-{id}-{index}", box_segment.id);
                    add_item(
                        items,
                        PartSpec {
                            id: format!("{drawer_id}-front"),
                            name: format!("Front szuflady{system_suffix}"),
                            category: "drawer-front".into(),
                            source_segment: source.clone(),
                            length_mm: front_width,
                            width_mm: front_height,
                            thickness_mm: board,
                            quantity: 1,
                            edges: default_front_edges(),
                        },
                    );
                    if *drawer_system == DrawerSystem::Boxed {
                        add_item(
                            items,
                            PartSpec {
                                id: format!("{drawer_id}-side"),
                                name: format!("Bok szuflady ({}, NL {runner})", profile.code),
                                category: "drawer-side".into(),
                                source_segment: source.clone(),
                                length_mm: runner,
                                width_mm: profile.side_height_mm,
                                thickness_mm: board,
                                quantity: 2,
                                edges: [None, None, None, None],
                            },
                        );
                    }
                    add_item(
                        items,
                        PartSpec {
                            id: format!("{drawer_id}-back"),
                            name: format!("Tył szuflady{system_suffix}"),
                            category: "drawer-back".into(),
                            source_segment: source.clone(),
                            length_mm: back_width,
                            width_mm: back_height,
                            thickness_mm: board,
                            quantity: 1,
                            edges: [None, None, None, None],
                        },
                    );
                    add_item(
                        items,
                        PartSpec {
                            id: format!("{drawer_id}-bottom"),
                            name: format!("Dno szuflady{system_suffix}"),
                            category: "drawer-bottom".into(),
                            source_segment: source.clone(),
                            length_mm: bottom_width,
                            width_mm: bottom_depth,
                            thickness_mm: board,
                            quantity: 1,
                            edges: [None, None, None, None],
                        },
                    );
                }
            }
            if *front {
                add_item(
                    items,
                    PartSpec {
                        id: format!("{}-front-{id}", box_segment.id),
                        name: "Front".into(),
                        category: "front".into(),
                        source_segment: source,
                        length_mm: width.saturating_sub(box_segment.front_gap.saturating_mul(2)),
                        width_mm: height.saturating_sub(box_segment.front_gap.saturating_mul(2)),
                        thickness_mm: box_segment.panel_thickness,
                        quantity: 1,
                        edges: default_front_edges(),
                    },
                );
            }
        }
        Segment::Split {
            id,
            direction,
            measured_segment,
            dimension_mm,
            first,
            second,
            ..
        } => {
            let source = format!("{} · {} · {}", box_segment.name, id, box_segment.id);
            let usable = match direction {
                Direction::Vertical => width.saturating_sub(box_segment.panel_thickness),
                Direction::Horizontal => height.saturating_sub(box_segment.panel_thickness),
            };
            let other = usable.saturating_sub(*dimension_mm);
            let (first_size, second_size) = if *measured_segment == MeasuredSegment::First {
                (*dimension_mm, other)
            } else {
                (other, *dimension_mm)
            };
            match direction {
                Direction::Vertical => {
                    add_item(
                        items,
                        PartSpec {
                            id: format!("{}-divider-{id}", box_segment.id),
                            name: "Przegroda pionowa".into(),
                            category: "divider".into(),
                            source_segment: source,
                            length_mm: height,
                            width_mm: box_segment
                                .depth
                                .saturating_sub(box_segment.panel_thickness),
                            thickness_mm: box_segment.panel_thickness,
                            quantity: 1,
                            edges: [Some(default_edge()), None, None, None],
                        },
                    );
                    visit_inner(items, box_segment, first, first_size, height);
                    visit_inner(items, box_segment, second, second_size, height);
                }
                Direction::Horizontal => {
                    add_item(
                        items,
                        PartSpec {
                            id: format!("{}-divider-{id}", box_segment.id),
                            name: "Przegroda pozioma".into(),
                            category: "divider".into(),
                            source_segment: source,
                            length_mm: width,
                            width_mm: box_segment
                                .depth
                                .saturating_sub(box_segment.panel_thickness),
                            thickness_mm: box_segment.panel_thickness,
                            quantity: 1,
                            edges: [Some(default_edge()), None, None, None],
                        },
                    );
                    visit_inner(items, box_segment, first, width, first_size);
                    visit_inner(items, box_segment, second, width, second_size);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn box_with(root: Segment) -> CabinetBox {
        CabinetBox {
            id: Uuid::new_v4(),
            name: "BOX 1".into(),
            width: 2000,
            height: 2400,
            depth: 600,
            panel_thickness: 18,
            front_gap: 2,
            stacked_on_box_id: None,
            carcass_join: CarcassJoin::default(),
            root,
        }
    }

    fn cabinet(root: Segment) -> Cabinet {
        Cabinet {
            schema_version: CURRENT_SCHEMA_VERSION,
            material: default_material(),
            edge_overrides: HashMap::new(),
            plinth_height_mm: default_plinth_height(),
            left_filler_mm: None,
            right_filler_mm: None,
            top_filler_mm: None,
            boxes: vec![box_with(root)],
        }
    }

    fn leaf() -> Segment {
        Segment::Leaf {
            id: Uuid::new_v4(),
            content: Content::Empty,
            count: 0,
            front: false,
            drawer_system: DrawerSystem::Boxed,
            drawer_side_height: "H100".into(),
            drawer_runner_length_mm: 500,
        }
    }

    #[test]
    fn validates_absolute_dimension_splits() {
        let split = Segment::Split {
            id: Uuid::new_v4(),
            direction: Direction::Horizontal,
            measured_segment: MeasuredSegment::Second,
            dimension_mm: 600,
            ratio: None,
            first: Box::new(leaf()),
            second: Box::new(leaf()),
        };
        assert!(cabinet(split).validate().is_ok());
    }

    #[test]
    fn migrates_nested_legacy_ratios_to_millimetres() {
        let old_json = serde_json::json!({
            "width": 2000, "height": 2400, "depth": 600,
            "panelThickness": 18, "frontGap": 2,
            "root": {
                "type":"split", "id":Uuid::new_v4(), "direction":"vertical", "ratio":0.5,
                "first":{"type":"split","id":Uuid::new_v4(),"direction":"horizontal","ratio":0.4,
                    "first":{"type":"leaf","id":Uuid::new_v4(),"content":"empty","count":0,"front":false},
                    "second":{"type":"leaf","id":Uuid::new_v4(),"content":"empty","count":0,"front":false}},
                "second":{"type":"leaf","id":Uuid::new_v4(),"content":"empty","count":0,"front":false}
            }
        });
        let mut cabinet: Cabinet = serde_json::from_value(old_json).unwrap();
        cabinet.migrate_legacy().unwrap();
        assert_eq!(cabinet.boxes.len(), 1);
        let Segment::Split {
            dimension_mm,
            ref first,
            ..
        } = cabinet.boxes[0].root
        else {
            panic!("expected split");
        };
        assert_eq!(dimension_mm, 973);
        let Segment::Split { dimension_mm, .. } = first.as_ref() else {
            panic!("expected nested split");
        };
        assert_eq!(*dimension_mm, 938);
        assert!(cabinet.validate().is_ok());
    }

    #[test]
    fn migrates_legacy_edge_overrides_and_keeps_the_box_id_stable() {
        let shelf_id = Uuid::new_v4();
        let old_json = serde_json::json!({
            "schemaVersion": 2,
            "width": 2000,
            "height": 2400,
            "depth": 600,
            "panelThickness": 18,
            "frontGap": 2,
            "edgeOverrides": {
                "top": [{"code":"PVC","thicknessMm":2}, null, null, null],
                format!("shelf-{shelf_id}-0"): [{"code":"ABS","thicknessMm":2}, null, null, null],
                format!("front-{shelf_id}"): [{"code":"PVC","thicknessMm":2}, null, null, null]
            },
            "root": {
                "type": "leaf",
                "id": shelf_id,
                "content": "shelves",
                "count": 1,
                "front": true
            }
        });

        let mut first: Cabinet = serde_json::from_value(old_json.clone()).unwrap();
        first.migrate_legacy().unwrap();
        let mut second: Cabinet = serde_json::from_value(old_json).unwrap();
        second.migrate_legacy().unwrap();
        assert_eq!(first.boxes[0].id, second.boxes[0].id);

        let box_id = first.boxes[0].id;
        assert!(first.edge_overrides.contains_key(&format!("{box_id}-top")));
        assert!(
            first
                .edge_overrides
                .contains_key(&format!("{box_id}-shelf-{shelf_id}-0"))
        );
        assert!(
            first
                .edge_overrides
                .contains_key(&format!("{box_id}-front-{shelf_id}"))
        );

        let list = generate_cut_list(&first);
        let shelf = list
            .items
            .iter()
            .find(|item| item.category == "shelf")
            .unwrap();
        assert_eq!(shelf.edges[0].as_ref().unwrap().thickness_mm, 2);
        let front = list
            .items
            .iter()
            .find(|item| item.category == "front")
            .unwrap();
        assert_eq!(front.edges[0].as_ref().unwrap().code, "PVC");
    }

    #[test]
    fn rejects_split_outside_available_space() {
        let split = Segment::Split {
            id: Uuid::new_v4(),
            direction: Direction::Vertical,
            measured_segment: MeasuredSegment::First,
            dimension_mm: 3000,
            ratio: None,
            first: Box::new(leaf()),
            second: Box::new(leaf()),
        };
        assert!(cabinet(split).validate().is_err());
    }

    #[test]
    fn refuses_to_rewrite_a_future_schema() {
        let mut cabinet = cabinet(leaf());
        cabinet.schema_version = CURRENT_SCHEMA_VERSION + 1;
        assert!(cabinet.migrate_legacy().is_err());
    }

    #[test]
    fn rejects_drawers_that_cannot_fit_their_board_parts() {
        let mut small_box = box_with(Segment::Leaf {
            id: Uuid::new_v4(),
            content: Content::Drawers,
            count: 20,
            front: false,
            drawer_system: DrawerSystem::Boxed,
            drawer_side_height: "H100".into(),
            drawer_runner_length_mm: 500,
        });
        small_box.width = 300;
        small_box.height = 300;
        small_box.depth = 200;
        small_box.panel_thickness = 40;
        let small = Cabinet {
            schema_version: CURRENT_SCHEMA_VERSION,
            material: default_material(),
            edge_overrides: HashMap::new(),
            plinth_height_mm: default_plinth_height(),
            left_filler_mm: None,
            right_filler_mm: None,
            top_filler_mm: None,
            boxes: vec![small_box],
        };
        assert!(small.validate().is_err());
    }

    #[test]
    fn rejects_shelves_that_overlap_in_a_short_segment() {
        let mut small_box = box_with(Segment::Leaf {
            id: Uuid::new_v4(),
            content: Content::Shelves,
            count: 4,
            front: false,
            drawer_system: DrawerSystem::Boxed,
            drawer_side_height: "H100".into(),
            drawer_runner_length_mm: 500,
        });
        small_box.width = 500;
        small_box.height = 300;
        small_box.depth = 400;
        small_box.panel_thickness = 40;
        let small = Cabinet {
            schema_version: CURRENT_SCHEMA_VERSION,
            material: default_material(),
            edge_overrides: HashMap::new(),
            plinth_height_mm: default_plinth_height(),
            left_filler_mm: None,
            right_filler_mm: None,
            top_filler_mm: None,
            boxes: vec![small_box],
        };
        assert!(small.validate().is_err());
    }

    #[test]
    fn rejects_duplicate_box_or_segment_ids() {
        let root = leaf();
        let mut first = box_with(root.clone());
        first.name = "BOX 1".into();
        let mut second = box_with(root);
        second.name = "BOX 2".into();
        let duplicate = Cabinet {
            schema_version: CURRENT_SCHEMA_VERSION,
            material: default_material(),
            edge_overrides: HashMap::new(),
            plinth_height_mm: default_plinth_height(),
            left_filler_mm: None,
            right_filler_mm: None,
            top_filler_mm: None,
            boxes: vec![first, second],
        };
        assert!(duplicate.validate().is_err());
    }

    #[test]
    fn generated_modules_are_valid_and_deterministic_except_ids() {
        let params = ModuleParameters {
            width: 1200,
            height: 2100,
            depth: 550,
            panel_thickness: 18,
            front_gap: 2,
            shelf_count: 3,
            drawer_count: 4,
        };
        for module in modules() {
            let generated = generate_module(module.id, params.clone()).unwrap();
            assert!(generated.validate().is_ok());
            assert_eq!(generated.boxes[0].width, 1200);
        }
    }

    #[test]
    fn drawer_module_does_not_add_a_duplicate_outer_front() {
        let generated = generate_module(
            "drawers",
            ModuleParameters {
                width: 1200,
                height: 2100,
                depth: 550,
                panel_thickness: 18,
                front_gap: 2,
                shelf_count: 3,
                drawer_count: 4,
            },
        )
        .unwrap();
        let list = generate_cut_list(&generated);
        assert_eq!(
            list.items
                .iter()
                .filter(|item| item.category == "drawer-front")
                .map(|item| item.quantity)
                .sum::<u32>(),
            4
        );
        assert!(!list.items.iter().any(|item| item.category == "front"));
    }

    #[test]
    fn box_module_cut_list_contains_carcass_and_default_plinth() {
        let generated = generate_module(
            "custom",
            ModuleParameters {
                width: 1200,
                height: 2100,
                depth: 550,
                panel_thickness: 18,
                front_gap: 2,
                shelf_count: 0,
                drawer_count: 0,
            },
        )
        .unwrap();
        let list = generate_cut_list(&generated);
        assert_eq!(list.items.len(), 6);
        assert_eq!(list.total_items, 6);
        assert!(
            list.items
                .iter()
                .all(|item| item.category == "carcass" || item.category == "plinth")
        );
        assert_eq!(list.edge_summary.len(), 1);
        assert_eq!(list.edge_summary[0].code, "ABS");
        assert_eq!(list.edge_summary[0].thickness_mm, 1);
        assert_eq!(list.edge_summary[0].edge_count, 6);
    }

    #[test]
    fn cut_list_includes_production_fronts_and_banding_summary() {
        let root = Segment::Leaf {
            id: Uuid::new_v4(),
            content: Content::Shelves,
            count: 2,
            front: true,
            drawer_system: DrawerSystem::Boxed,
            drawer_side_height: "H100".into(),
            drawer_runner_length_mm: 500,
        };
        let list = generate_cut_list(&cabinet(root));
        assert!(list.items.iter().any(|item| item.category == "front"));
        assert!(list.items.iter().any(|item| item.category == "shelf"));
        assert!(!list.edge_summary.is_empty());
    }

    #[test]
    fn cut_list_does_not_group_parts_with_different_edge_settings() {
        let segment_id = Uuid::new_v4();
        let mut test_cabinet = cabinet(Segment::Leaf {
            id: segment_id,
            content: Content::Shelves,
            count: 2,
            front: false,
            drawer_system: DrawerSystem::Boxed,
            drawer_side_height: "H100".into(),
            drawer_runner_length_mm: 500,
        });
        let box_id = test_cabinet.boxes[0].id;
        test_cabinet.edge_overrides.insert(
            format!("{box_id}-shelf-{segment_id}-0"),
            [
                Some(EdgeBanding {
                    code: "ABS".into(),
                    thickness_mm: 2,
                }),
                None,
                None,
                None,
            ],
        );
        let list = generate_cut_list(&test_cabinet);
        let shelves = list
            .items
            .iter()
            .filter(|item| item.category == "shelf")
            .collect::<Vec<_>>();
        assert_eq!(shelves.len(), 2);
        assert!(shelves.iter().all(|item| item.quantity == 1));
        assert!(list.edge_summary.len() >= 2);
    }

    #[test]
    fn drawer_cut_list_includes_all_parts_in_the_adopted_box_model() {
        let root = Segment::Leaf {
            id: Uuid::new_v4(),
            content: Content::Drawers,
            count: 2,
            front: false,
            drawer_system: DrawerSystem::Boxed,
            drawer_side_height: "H100".into(),
            drawer_runner_length_mm: 500,
        };
        let list = generate_cut_list(&cabinet(root));
        for category in [
            "drawer-front",
            "drawer-side",
            "drawer-back",
            "drawer-bottom",
        ] {
            assert!(list.items.iter().any(|item| item.category == category));
        }
        assert_eq!(list.total_items, 16);
    }

    #[test]
    fn boxed_drawer_parts_use_runner_and_panel_dimensions() {
        let mut thick_box = box_with(Segment::Leaf {
            id: Uuid::new_v4(),
            content: Content::Drawers,
            count: 1,
            front: false,
            drawer_system: DrawerSystem::Boxed,
            drawer_side_height: "H100".into(),
            drawer_runner_length_mm: 350,
        });
        thick_box.width = 1000;
        thick_box.height = 1000;
        thick_box.depth = 500;
        thick_box.panel_thickness = 40;
        let thick = Cabinet {
            schema_version: CURRENT_SCHEMA_VERSION,
            material: default_material(),
            edge_overrides: HashMap::new(),
            plinth_height_mm: default_plinth_height(),
            left_filler_mm: None,
            right_filler_mm: None,
            top_filler_mm: None,
            boxes: vec![thick_box],
        };
        assert!(thick.validate().is_ok());
        let list = generate_cut_list(&thick);
        let bottom = list
            .items
            .iter()
            .find(|item| item.category == "drawer-bottom")
            .unwrap();
        assert_eq!(bottom.length_mm, 814);
        assert_eq!(bottom.width_mm, 270);
        let side = list
            .items
            .iter()
            .find(|item| item.category == "drawer-side")
            .unwrap();
        assert_eq!(side.length_mm, 350);
        assert_eq!(side.width_mm, 100);
    }

    #[test]
    fn system_drawer_cut_list_omits_wooden_sides() {
        let root = Segment::Leaf {
            id: Uuid::new_v4(),
            content: Content::Drawers,
            count: 2,
            front: false,
            drawer_system: DrawerSystem::Blum,
            drawer_side_height: "N".into(),
            drawer_runner_length_mm: 500,
        };
        let list = generate_cut_list(&cabinet(root));
        assert!(!list.items.iter().any(|item| item.category == "drawer-side"));
        assert!(
            list.items
                .iter()
                .any(|item| item.name == "Front szuflady (Blum N, NL 500)")
        );
        assert_eq!(list.total_items, 12);
    }

    #[test]
    fn multi_box_cut_list_contains_each_box_carcass() {
        let first = box_with(leaf());
        let mut second = box_with(leaf());
        second.name = "BOX 2".into();
        let multi = Cabinet {
            schema_version: CURRENT_SCHEMA_VERSION,
            material: default_material(),
            edge_overrides: HashMap::new(),
            plinth_height_mm: default_plinth_height(),
            left_filler_mm: None,
            right_filler_mm: None,
            top_filler_mm: None,
            boxes: vec![first, second],
        };
        let list = generate_cut_list(&multi);
        // 4 carcass + 2 plinth per box = 6, two boxes = 12
        assert_eq!(list.total_items, 12);
        assert_eq!(
            list.items
                .iter()
                .filter(|item| item.source_segment.contains("BOX 2"))
                .count(),
            6
        );
        assert!(list.items.iter().any(|item| item.category == "plinth"));
    }

    #[test]
    fn cut_list_reports_finished_and_unbanded_dimensions() {
        let segment_id = Uuid::new_v4();
        let mut test_cabinet = cabinet(Segment::Leaf {
            id: segment_id,
            content: Content::Empty,
            count: 0,
            front: true,
            drawer_system: DrawerSystem::Boxed,
            drawer_side_height: "H100".into(),
            drawer_runner_length_mm: 500,
        });
        let box_id = test_cabinet.boxes[0].id;
        test_cabinet.edge_overrides.insert(
            format!("{box_id}-front-{segment_id}"),
            [
                Some(EdgeBanding {
                    code: "ABS".into(),
                    thickness_mm: 2,
                }),
                Some(EdgeBanding {
                    code: "ABS".into(),
                    thickness_mm: 2,
                }),
                None,
                None,
            ],
        );
        let list = generate_cut_list(&test_cabinet);
        let front = list
            .items
            .iter()
            .find(|item| item.category == "front")
            .unwrap();
        assert_eq!(front.length_mm, 1960);
        assert_eq!(front.substrate_length_mm, 1956);
        assert_eq!(front.width_mm, 2360);
        assert_eq!(front.substrate_width_mm, 2360);
    }
}
