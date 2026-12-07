use std::collections::{BTreeMap, BinaryHeap};
use sudoku::bit_set::BitSet;
use sudoku::cell_set::CellSet;
use sudoku::digit_set::DigitSet;
use sudoku::grid::Grid;
use crate::solve_error::SolveError;
use crate::solve_event::SolveEvent;
use crate::solve_strategy::{SolveStrategy, SolveStrategyName};
use crate::solver::Solver;

pub struct RegionSubGroupStrategy;

impl SolveStrategy for RegionSubGroupStrategy {
    fn new() -> Self {
        Self
    }

    fn get_name(&self) -> SolveStrategyName {
        SolveStrategyName::RegionSubGroup
    }

    fn try_strategy(&self, solver: &Solver, grid: &Grid) -> Result<BinaryHeap<SolveEvent>, SolveError> {
        let mut heap = BinaryHeap::new();
        for region in solver.get_full_regions() {
            let (pairs, events) = self.find_pairs(region, grid);
            if events.len() > 0 {
                heap.extend(events);
                continue;
            }
            // if there were no events, try to find triples next.
            let mut remainder = region.clone();
            for pair in pairs.iter() {
                remainder.remove_all(pair);
            }
            let (_, events) = self.find_triples(region, grid);
            if events.len() > 0 {
                heap.extend(events);
                continue;
            }
            // TODO: quadruples, if it ever seems worth it
        }
        Ok(heap)
    }
}

impl RegionSubGroupStrategy {

    fn find_pairs(&self, region: &CellSet, grid: &Grid) -> (Vec<CellSet>, Vec<SolveEvent>) {
        let mut map = BTreeMap::new();
        let mut pairs = Vec::new();
        for coord in region.clone().into_iter() {
            if grid.get_cell(coord).has_digit() {
                continue;
            }
            let digits = grid.get_cell(coord).get_possible_digits().unwrap();
            if digits.size() == 2 {
                if map.contains_key(digits) {
                    let mut pair = CellSet::single(coord);
                    pair.insert(*(map.get(digits).unwrap()));
                    pairs.push(pair);
                } else {
                    map.insert(*digits, coord);
                }
            }
        }
        let mut events = Vec::new();
        if pairs.len() > 0 {
            for pair in pairs.iter() {
                let digits = grid.get_cell(pair.first().unwrap()).get_possible_digits().unwrap();
                for coord in region.into_iter() {
                    if !pair.contains(coord) && !grid.get_cell(coord).has_digit() {
                        let intersection = DigitSet::intersection(digits, grid.get_cell(coord).get_possible_digits().unwrap());
                        if intersection.size() > 0 {
                            events.push(SolveEvent::RemoveDigitPossibilities(coord, intersection));
                        }
                    }
                }
            }
        }
        (pairs, events)
    }

    fn find_triples(&self, region: &CellSet, grid: &Grid) -> (Vec<CellSet>, Vec<SolveEvent>) {
        let mut map: BTreeMap<DigitSet, CellSet> = BTreeMap::new();
        let mut triples = Vec::new();
        for coord in region.clone().into_iter() {
            if grid.get_cell(coord).has_digit() {
                continue;
            }
            let digits = grid.get_cell(coord).get_possible_digits().unwrap();
            if digits.size() > 3 {
                continue;
            }
            // there are three possibilities:
            // 1) this exact key is in the map:
            //      add this cell to the map at that key
            // 2) another key is in the map with |U(key, digit)| = 3
            //      modify that key to the union, and put the combined cell set back in the map
            // 3) digits doesn't match anything in the mpa
            //      make a new entry
            if map.contains_key(digits) {
                // case 1
                let triple = map.get_mut(digits).unwrap();
                triple.insert(coord);
                if triple.size() == 3 {
                    triples.push(triple.clone());
                }
            } else {
                // either case 2 or 3, check the keys to determine
                let mut found_key = None;
                for key in map.keys() {
                    let union = DigitSet::union(key, digits);
                    if union.size() == 3 {
                        found_key = Some(key.clone());
                        break;
                    }
                }
                if let Some(key) = found_key {
                    // case 2
                    let mut cells = map.remove(&key).unwrap();
                    cells.insert(coord);
                    let union = DigitSet::union(&key, digits);
                    map.insert(union, cells.clone());
                    if cells.size() == 3 {
                        triples.push(cells);
                    }
                } else {
                    // case 3
                    map.insert(*digits, CellSet::single(coord));
                }
            }
        }
        let mut events = Vec::new();
        if triples.len() > 0 {
            for triple in triples.iter() {
                // the triple has three elements, and the union of the DigitSet's of any two
                // will always give the full triple (otherwise they would be a pair)
                let first_digits = grid.get_cell(triple.first().unwrap()).get_possible_digits().unwrap();
                let last_digits = grid.get_cell(triple.last().unwrap()).get_possible_digits().unwrap();
                let digits = DigitSet::union(first_digits, last_digits);
                for coord in region.into_iter() {
                    if !triple.contains(coord) && !grid.get_cell(coord).has_digit() {
                        let intersection = DigitSet::intersection(&digits, grid.get_cell(coord).get_possible_digits().unwrap());
                        if intersection.size() > 0 {
                            events.push(SolveEvent::RemoveDigitPossibilities(coord, intersection));
                        }
                    }
                }
            }
        }
        (triples, events)
    }
}
