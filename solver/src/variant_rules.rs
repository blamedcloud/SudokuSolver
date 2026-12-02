use std::collections::{BTreeMap, BTreeSet};
use sudoku::bit_set::BitSet;
use sudoku::cell_set::{CellCoords, CellSet, GRID_SIZE};
use sudoku::digit::Digit;
use sudoku::grid::Grid;
use crate::solve_error::SolveError;
use crate::solve_event::SolveEvent;
use crate::solver::Solver;
use crate::variant_rules::arrow_rule::ArrowRule;
use crate::variant_rules::variant_builder::VariantBuilder;

pub mod arrow_rule;
pub mod variant_builder;

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
pub enum VariantName {
    Arrow,
}

pub trait CellConstraints {
    fn get_name(&self) -> VariantName;

    fn update_map(&self, constraint_map: &mut BTreeMap<CellCoords, BTreeSet<VariantName>>);

    fn constrains_cell(&self, coords: CellCoords) -> bool;

    fn check_constraint(&self, solver: &Solver, grid: &Grid) -> Result<Vec<SolveEvent>, SolveError>;

    fn validate(&self, grid: &Grid) -> bool;
}

// I used a builder pattern for this struct because I wanted to separate the mutable and immutable
// parts. This was useful because I wanted to "compile" stuff like vision and full_regions once
// when the struct is ready to be used rather than need to think about updating them.
pub struct VariantManager {
    arrows: Option<Vec<ArrowRule>>,
    full_regions: Vec<CellSet>,
    vision: [CellSet; GRID_SIZE as usize],
    constrained_cells: BTreeMap<CellCoords, BTreeSet<VariantName>>,
}

impl VariantManager {

    pub fn new() -> Self {
        VariantBuilder::new().into()
    }

    pub fn get_full_regions(&self) -> &Vec<CellSet> {
        &self.full_regions
    }

    pub fn get_vision(&self, coords: CellCoords) -> CellSet {
        self.vision[coords.get_index() as usize]
    }

    pub fn see_each_other(&self, coord1: CellCoords, coord2: CellCoords) -> bool {
        self.get_vision(coord1).contains(coord2)
    }

    pub fn is_cell_constrained(&self, coords: CellCoords) -> bool {
        self.constrained_cells.contains_key(&coords)
    }

    pub fn get_every_constraint(&self) -> Vec<(VariantName, usize)> {
        let mut constraints = Vec::new();
        let num_arrows = self.arrows.as_ref().map(|a| a.len()).unwrap_or(0);
        for i in 0..num_arrows {
            constraints.push((VariantName::Arrow, i));
        }
        constraints
    }

    pub fn get_cell_constraints(&self, coords: CellCoords) -> Vec<(VariantName, usize)> {
        let mut constraints = Vec::new();
        if let Some(variants) = self.constrained_cells.get(&coords) {
            for variant in variants {
                match variant {
                    VariantName::Arrow => {
                        if let Some(arrows) = self.arrows.as_ref() {
                            for (index, arrow) in arrows.iter().enumerate() {
                                if arrow.constrains_cell(coords) {
                                    constraints.push((VariantName::Arrow, index));
                                }
                            }
                        }
                    },
                }
            }
        }
        constraints
    }

    pub fn get_constraint(&self, name: VariantName, index: usize) -> Result<&impl CellConstraints, SolveError> {
        match name {
            VariantName::Arrow => {
                if let Some(Some(arrow)) = self.arrows.as_ref().map(|vec| vec.get(index)) {
                    Ok(arrow)
                } else {
                    Err(SolveError::ConstraintNotFound(name, index))
                }
            }
        }
    }

    pub fn get_arrows(&self) -> &Option<Vec<ArrowRule>> {
        &self.arrows
    }

    pub fn validate(&self, grid: &Grid) -> bool {
        if let Some(arrows) = self.arrows.as_ref() && arrows.len() > 0 {
            for arrow in arrows {
                if !arrow.validate(&grid) {
                    return false;
                }
            }
        }
        true
    }
}

impl From<VariantBuilder> for VariantManager {
    fn from(builder: VariantBuilder) -> Self {
        let mut arrows: Option<Vec<ArrowRule>> = None;
        if builder.arrows.len() > 0 {
            arrows = Some(builder.arrows.into_iter().collect());
        }

        // set up the region vec
        let mut full_regions = Vec::new();
        for digit in Digit::iterator() {
            full_regions.push(CellSet::new_row(digit));
            full_regions.push(CellSet::new_column(digit));
            full_regions.push(CellSet::new_box(digit));
        }

        // set up the vision array
        let mut vision = std::array::from_fn(|_| CellSet::new());
        for coords in CellSet::full().into_iter() {
            let mut cell_vision = CellSet::get_default_vision(coords);
            cell_vision.remove(coords);
            vision[coords.get_index() as usize] = cell_vision;
        }

        let mut constrained_cells = BTreeMap::new();
        if arrows.is_some() {
            for arrow in arrows.as_ref().unwrap().iter() {
                arrow.update_map(&mut constrained_cells);
            }
        }

        Self {
            arrows,
            full_regions,
            vision,
            constrained_cells,
        }
    }
}
