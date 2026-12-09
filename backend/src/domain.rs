use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::AppError;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Cabinet {
    pub width: u32,
    pub height: u32,
    pub depth: u32,
    pub panel_thickness: u32,
    pub front_gap: u32,
    pub root: Segment,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Segment {
    Leaf {
        id: Uuid,
        content: Content,
        count: u8,
        front: bool,
    },
    Split {
        id: Uuid,
        direction: Direction,
        ratio: f64,
        first: Box<Segment>,
        second: Box<Segment>,
    },
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Content {
    Empty,
    Shelves,
    Drawers,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Direction {
    Vertical,
    Horizontal,
}

impl Cabinet {
    pub fn validate(&self) -> Result<(), AppError> {
        if !(300..=6000).contains(&self.width)
            || !(300..=4000).contains(&self.height)
            || !(200..=1200).contains(&self.depth)
            || !(12..=40).contains(&self.panel_thickness)
            || self.front_gap > 20
        {
            return Err(AppError::Validation(
                "Wymiary muszą mieścić się w dozwolonych zakresach.".into(),
            ));
        }

        let mut ids = HashSet::new();
        validate_segment(
            &self.root,
            self.width.saturating_sub(2 * self.panel_thickness) as f64,
            self.height.saturating_sub(2 * self.panel_thickness) as f64,
            self.panel_thickness,
            0,
            &mut ids,
        )
    }
}

fn validate_segment(
    segment: &Segment,
    width: f64,
    height: f64,
    panel_thickness: u32,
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
        Segment::Leaf { .. } if width < 100.0 || height < 100.0 => {
            Err(AppError::Validation("Segment jest zbyt mały.".into()))
        }
        Segment::Leaf { .. } => Ok(()),
        Segment::Split {
            direction,
            ratio,
            first,
            second,
            ..
        } => {
            if !ratio.is_finite() || !(0.05..=0.95).contains(ratio) {
                return Err(AppError::Validation(
                    "Proporcja podziału musi wynosić od 5% do 95%.".into(),
                ));
            }
            match direction {
                Direction::Vertical => {
                    let usable = width - f64::from(panel_thickness);
                    let first_width = usable * ratio;
                    let second_width = usable - first_width;
                    if first_width < 100.0 || second_width < 100.0 {
                        return Err(AppError::Validation(
                            "Podział pozostawiłby zbyt mały segment.".into(),
                        ));
                    }
                    validate_segment(first, first_width, height, panel_thickness, depth + 1, ids)?;
                    validate_segment(
                        second,
                        second_width,
                        height,
                        panel_thickness,
                        depth + 1,
                        ids,
                    )
                }
                Direction::Horizontal => {
                    let usable = height - f64::from(panel_thickness);
                    let first_height = usable * ratio;
                    let second_height = usable - first_height;
                    if first_height < 100.0 || second_height < 100.0 {
                        return Err(AppError::Validation(
                            "Podział pozostawiłby zbyt mały segment.".into(),
                        ));
                    }
                    validate_segment(first, width, first_height, panel_thickness, depth + 1, ids)?;
                    validate_segment(
                        second,
                        width,
                        second_height,
                        panel_thickness,
                        depth + 1,
                        ids,
                    )
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cabinet(root: Segment) -> Cabinet {
        Cabinet {
            width: 2000,
            height: 2400,
            depth: 600,
            panel_thickness: 18,
            front_gap: 2,
            root,
        }
    }

    fn leaf() -> Segment {
        Segment::Leaf {
            id: Uuid::new_v4(),
            content: Content::Empty,
            count: 0,
            front: false,
        }
    }

    #[test]
    fn accepts_valid_nested_segments() {
        let cabinet = cabinet(Segment::Split {
            id: Uuid::new_v4(),
            direction: Direction::Vertical,
            ratio: 0.5,
            first: Box::new(Segment::Split {
                id: Uuid::new_v4(),
                direction: Direction::Horizontal,
                ratio: 0.4,
                first: Box::new(leaf()),
                second: Box::new(leaf()),
            }),
            second: Box::new(leaf()),
        });
        assert!(cabinet.validate().is_ok());
    }

    #[test]
    fn rejects_duplicate_ids_and_invalid_ratios() {
        let id = Uuid::new_v4();
        let duplicate = Segment::Split {
            id,
            direction: Direction::Vertical,
            ratio: 0.5,
            first: Box::new(Segment::Leaf {
                id,
                content: Content::Empty,
                count: 0,
                front: false,
            }),
            second: Box::new(leaf()),
        };
        assert!(cabinet(duplicate).validate().is_err());
        let invalid = Segment::Split {
            id: Uuid::new_v4(),
            direction: Direction::Horizontal,
            ratio: f64::NAN,
            first: Box::new(leaf()),
            second: Box::new(leaf()),
        };
        assert!(cabinet(invalid).validate().is_err());
    }
}
