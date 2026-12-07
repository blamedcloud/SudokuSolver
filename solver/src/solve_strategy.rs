pub mod only_available_cell;
pub mod group_intersection;
pub mod arrow_has_digit;
pub mod arrow_pairs;
pub mod region_subgroup;
pub mod pair_vision_overlap;
pub mod triple_vision_overlap;

use std::collections::{BTreeSet, BinaryHeap};
use sudoku::grid::Grid;
use crate::solve_error::SolveError;
use crate::solve_event::SolveEvent;
use crate::solve_strategy::arrow_has_digit::ArrowHasDigitStrategy;
use crate::solve_strategy::arrow_pairs::ArrowPairStrategy;
use crate::solve_strategy::group_intersection::GroupIntersectionStrategy;
use crate::solve_strategy::only_available_cell::OnlyAvailableCellStrategy;
use crate::solve_strategy::pair_vision_overlap::PairVisionOverlapStrategy;
use crate::solve_strategy::region_subgroup::RegionSubGroupStrategy;
use crate::solve_strategy::triple_vision_overlap::TripleVisionOverlapStrategy;
use crate::solver::Solver;

const GROUP_SIZE: u8 = 9; // a full group of every digit has 9 cells

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
pub enum SolveStrategyName {
    OnlyAvailableCell,
    GroupIntersection,
    RegionSubGroup,
    PairVisionOverlap,
    TripleVisionOverlap,
    ArrowHasDigit,
    ArrowPairs,
}

impl SolveStrategyName {
    pub fn full_strategy_list() -> Vec<Box<dyn SolveStrategy>> {
        let mut vec: Vec<Box<dyn SolveStrategy>> = Vec::new();
        vec.push(Box::new(OnlyAvailableCellStrategy));
        vec.push(Box::new(GroupIntersectionStrategy));
        vec.push(Box::new(RegionSubGroupStrategy));
        vec.push(Box::new(PairVisionOverlapStrategy));
        vec.push(Box::new(TripleVisionOverlapStrategy));
        vec.push(Box::new(ArrowHasDigitStrategy));
        vec.push(Box::new(ArrowPairStrategy));
        vec
    }
}

pub trait SolveStrategy {
    fn new() -> Self where Self: Sized;

    fn get_name(&self) -> SolveStrategyName;
    fn try_strategy(&self, solver: &Solver, grid: &Grid) -> Result<BinaryHeap<SolveEvent>, SolveError>;
}

// Solve strategies should ideally be ordered from least computationally
// expensive to most expensive. (Maybe also by how likely they are to help?)
pub struct StrategyManager {
    strategy_vec: Option<Vec<Box<dyn SolveStrategy>>>,
    strategy_set: Option<BTreeSet<SolveStrategyName>>,
}

impl StrategyManager {
    pub fn new() -> Self {
        Self {
            strategy_vec: None,
            strategy_set: None,
        }
    }

    pub fn empty() -> Self {
        Self {
            strategy_vec: Some(Vec::new()),
            strategy_set: Some(BTreeSet::new()),
        }
    }

    pub fn singleton(strategy: impl SolveStrategy + 'static) -> Self {
        let mut strategy_set = BTreeSet::new();
        strategy_set.insert(strategy.get_name());
        let mut strategy_vec: Vec<Box<dyn SolveStrategy>> = Vec::new();
        strategy_vec.push(Box::new(strategy));
        Self {
            strategy_vec: Some(strategy_vec),
            strategy_set: Some(strategy_set),
        }
    }

    pub fn add_strategy(&mut self, strategy: impl SolveStrategy + 'static) {
        if self.strategy_set.is_none() {
            self.strategy_set = Some(BTreeSet::new());
            self.strategy_set.as_mut().unwrap().insert(strategy.get_name());
            self.strategy_vec = Some(vec![Box::new(strategy)]);
        } else {
            if !self.strategy_set.as_ref().unwrap().contains(&strategy.get_name()) {
                self.strategy_set.as_mut().unwrap().insert(strategy.get_name());
                self.strategy_vec.as_mut().unwrap().push(Box::new(strategy));
            }
        }
    }

    pub fn try_solve(&self, solver: &Solver, grid: &Grid) -> Result<BinaryHeap<SolveEvent>, SolveError> {
        if let Some(vec) = &self.strategy_vec {
            for strategy in vec.iter() {
                let heap = strategy.try_strategy(solver, grid)?;
                if heap.len() > 0 {
                    return Ok(heap);
                }
            }
        } else {
            for strategy in SolveStrategyName::full_strategy_list().iter() {
                let heap = strategy.try_strategy(solver, grid)?;
                if heap.len() > 0 {
                    return Ok(heap);
                }
            }
        }
        Ok(BinaryHeap::new())
    }
}
