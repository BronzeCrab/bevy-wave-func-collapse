use std::collections::VecDeque;

use rand::prelude::*;

#[derive(Debug, Clone, PartialEq)]
pub enum TileOption {
    Blank,
    Down,
    Left,
    Right,
    Up,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Left,
    Right,
    Top,
    Btm,
}

#[derive(Debug, Clone)]
pub struct Tile {
    pub collapsed: bool,
    pub options: Vec<TileOption>,
    pub i: usize,
    pub j: usize,
    pub can_be_collapsed: bool,
}

pub const DIM: usize = 7;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WfcError {
    Contradiction,
    NoCellToCollapse,
}

pub fn new_grid() -> Vec<Tile> {
    let mut grid: Vec<Tile> = vec![];
    for i in 0..DIM {
        for j in 0..DIM {
            grid.push(Tile {
                collapsed: false,
                options: vec![
                    TileOption::Blank,
                    TileOption::Down,
                    TileOption::Left,
                    TileOption::Right,
                    TileOption::Up,
                ],
                i,
                j,
                can_be_collapsed: true,
            });
        }
    }
    grid
}

pub fn find_intersection(a: &[TileOption], b: &[TileOption]) -> Vec<TileOption> {
    let mut res: Vec<TileOption> = vec![];
    for a_opt in a {
        if b.contains(a_opt) {
            res.push(a_opt.clone());
        }
    }
    res
}

/// Same adjacency table as before — only `&str` sides became `Side`.
pub fn get_possible_options(tile_opt: &TileOption, side: Side) -> Vec<TileOption> {
    match side {
        Side::Left => match tile_opt {
            TileOption::Blank => vec![TileOption::Blank, TileOption::Left],
            TileOption::Down => vec![TileOption::Down, TileOption::Right, TileOption::Up],
            TileOption::Left => vec![TileOption::Down, TileOption::Right, TileOption::Up],
            TileOption::Right => vec![TileOption::Blank, TileOption::Left],
            TileOption::Up => vec![TileOption::Right, TileOption::Down, TileOption::Up],
        },
        Side::Right => match tile_opt {
            TileOption::Blank => vec![TileOption::Blank, TileOption::Right],
            TileOption::Down => vec![TileOption::Down, TileOption::Left, TileOption::Up],
            TileOption::Left => vec![TileOption::Blank, TileOption::Right],
            TileOption::Right => vec![TileOption::Down, TileOption::Left, TileOption::Up],
            TileOption::Up => vec![TileOption::Left, TileOption::Down, TileOption::Up],
        },
        Side::Top => match tile_opt {
            TileOption::Blank => vec![TileOption::Blank, TileOption::Up],
            TileOption::Down => vec![TileOption::Blank, TileOption::Up],
            TileOption::Left => {
                vec![TileOption::Down, TileOption::Left, TileOption::Right]
            }
            TileOption::Right => {
                vec![TileOption::Down, TileOption::Left, TileOption::Right]
            }
            TileOption::Up => vec![TileOption::Left, TileOption::Right, TileOption::Down],
        },
        Side::Btm => match tile_opt {
            TileOption::Blank => vec![TileOption::Blank, TileOption::Down],
            TileOption::Down => vec![TileOption::Left, TileOption::Right, TileOption::Up],
            TileOption::Left => vec![TileOption::Left, TileOption::Right, TileOption::Up],
            TileOption::Right => vec![TileOption::Left, TileOption::Right, TileOption::Up],
            TileOption::Up => vec![TileOption::Blank, TileOption::Down],
        },
    }
}

fn neighbor_coords(i: usize, j: usize, side: Side) -> Option<(usize, usize)> {
    let i = i as i32;
    let j = j as i32;
    let (ni, nj) = match side {
        Side::Left => (i, j - 1),
        Side::Right => (i, j + 1),
        Side::Top => (i - 1, j),
        Side::Btm => (i + 1, j),
    };
    if ni >= 0 && nj >= 0 && ni < DIM as i32 && nj < DIM as i32 {
        Some((ni as usize, nj as usize))
    } else {
        None
    }
}

fn allowed_for_neighbor(cell_options: &[TileOption], side: Side) -> Vec<TileOption> {
    let mut allowed: Vec<TileOption> = vec![];
    for opt in cell_options {
        for candidate in get_possible_options(opt, side) {
            if !allowed.contains(&candidate) {
                allowed.push(candidate);
            }
        }
    }
    allowed
}

/// Cascade version of the old `update_near_cells_options`:
/// still intersects with `get_possible_options`, but keeps going while domains shrink.
pub fn update_near_cells_options(
    grid: &mut [Tile],
    collapsed_cell_i: usize,
    collapsed_cell_j: usize,
) -> Result<(), WfcError> {
    let start = collapsed_cell_i * DIM + collapsed_cell_j;
    let mut queue: VecDeque<usize> = VecDeque::new();
    queue.push_back(start);

    while let Some(idx) = queue.pop_front() {
        let i = grid[idx].i;
        let j = grid[idx].j;
        let cell_options = grid[idx].options.clone();

        for side in [Side::Left, Side::Right, Side::Top, Side::Btm] {
            let Some((ni, nj)) = neighbor_coords(i, j, side) else {
                continue;
            };
            let nidx = ni * DIM + nj;
            if grid[nidx].collapsed {
                continue;
            }

            let allowed = allowed_for_neighbor(&cell_options, side);
            let old_len = grid[nidx].options.len();
            grid[nidx].options = find_intersection(&grid[nidx].options, &allowed);

            if grid[nidx].options.is_empty() {
                return Err(WfcError::Contradiction);
            }
            if grid[nidx].options.len() != old_len {
                queue.push_back(nidx);
            }
        }
    }

    Ok(())
}

pub fn all_cell_collapsed(grid: &[Tile]) -> bool {
    for cell in grid {
        if !cell.collapsed {
            return false;
        }
    }
    true
}

pub fn find_and_mark_random_tile_with_low_entropy(
    grid: &mut [Tile],
) -> Result<Vec<usize>, WfcError> {
    let mut lowest_entropy: usize = usize::MAX;
    for i in 0..DIM {
        for j in 0..DIM {
            let grid_ind: usize = i * DIM + j;
            let grid_cell: &Tile = &grid[grid_ind];
            if !grid_cell.collapsed && grid_cell.options.len() < lowest_entropy {
                lowest_entropy = grid_cell.options.len();
            }
        }
    }

    let mut indexes_2_collapse: Vec<usize> = vec![];
    for i in 0..DIM {
        for j in 0..DIM {
            let grid_ind: usize = i * DIM + j;
            let grid_cell: &mut Tile = &mut grid[grid_ind];
            if !grid_cell.collapsed && grid_cell.options.len() == lowest_entropy {
                indexes_2_collapse.push(grid_ind);
                grid_cell.can_be_collapsed = true;
            } else if !grid_cell.collapsed {
                grid_cell.can_be_collapsed = false;
            }
        }
    }

    if indexes_2_collapse.is_empty() {
        return Err(WfcError::NoCellToCollapse);
    }
    Ok(indexes_2_collapse)
}

pub fn shuffle_tile_options(tile: &mut Tile) {
    if tile.options.is_empty() {
        return;
    }
    let mut rng: ThreadRng = rand::rng();
    tile.options.shuffle(&mut rng);
}

/// Try options (already shuffled) until one collapses + propagates without contradiction.
pub fn try_collapse_cell(grid: &mut Vec<Tile>, grid_ind: usize) -> Result<TileOption, WfcError> {
    if grid[grid_ind].options.is_empty() {
        return Err(WfcError::Contradiction);
    }

    let candidates = grid[grid_ind].options.clone();
    for tile_opt in candidates {
        let mut trial = grid.clone();
        trial[grid_ind].options = vec![tile_opt.clone()];
        trial[grid_ind].collapsed = true;
        let cell_i = trial[grid_ind].i;
        let cell_j = trial[grid_ind].j;

        if update_near_cells_options(&mut trial, cell_i, cell_j).is_ok() {
            *grid = trial;
            return Ok(tile_opt);
        }
    }

    Err(WfcError::Contradiction)
}
