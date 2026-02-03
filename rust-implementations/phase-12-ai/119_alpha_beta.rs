/// Alpha-Beta Pruning - Optimized Game Tree Search
/// Eliminates branches that cannot affect the final decision

fn main() {
    println!("Alpha-Beta Pruning");
    println!("==================\n");

    // Tic-Tac-Toe with Alpha-Beta
    let mut game = TicTacToe::new();

    // Set up a mid-game position
    game.make_move(1, 1); // X center
    game.make_move(0, 0); // O corner
    game.make_move(0, 2); // X corner

    println!("Current Board:");
    game.print();

    // Compare node counts
    println!("\nComparing Minimax vs Alpha-Beta:");

    let (_, minimax_nodes) = minimax_with_count(&game, game.x_turn);
    println!("Minimax explored {} nodes", minimax_nodes);

    let (_, ab_nodes) = alpha_beta_with_count(&game, i32::MIN, i32::MAX, game.x_turn);
    println!("Alpha-Beta explored {} nodes", ab_nodes);
    println!(
        "Reduction: {:.1}%",
        (1.0 - ab_nodes as f64 / minimax_nodes as f64) * 100.0
    );

    // Find best move
    let (best_move, score) = alpha_beta_best_move(&game, game.x_turn);
    println!(
        "\nBest move for {}: {:?} (score: {})",
        if game.x_turn { "X" } else { "O" },
        best_move,
        score
    );

    // Full game
    println!("\n--- Alpha-Beta Game ---");
    play_alpha_beta_game();
}

/// Tic-Tac-Toe game
#[derive(Clone)]
struct TicTacToe {
    board: [[Option<bool>; 3]; 3],
    x_turn: bool,
}

impl TicTacToe {
    fn new() -> Self {
        TicTacToe {
            board: [[None; 3]; 3],
            x_turn: true,
        }
    }

    fn make_move(&mut self, row: usize, col: usize) -> bool {
        if self.board[row][col].is_none() {
            self.board[row][col] = Some(self.x_turn);
            self.x_turn = !self.x_turn;
            true
        } else {
            false
        }
    }

    fn get_moves(&self) -> Vec<(usize, usize)> {
        let mut moves = Vec::new();
        for r in 0..3 {
            for c in 0..3 {
                if self.board[r][c].is_none() {
                    moves.push((r, c));
                }
            }
        }
        moves
    }

    fn apply(&self, (r, c): (usize, usize)) -> Self {
        let mut new = self.clone();
        new.make_move(r, c);
        new
    }

    fn is_terminal(&self) -> bool {
        self.winner().is_some() || self.get_moves().is_empty()
    }

    fn winner(&self) -> Option<bool> {
        for i in 0..3 {
            if self.board[i][0] == self.board[i][1]
                && self.board[i][1] == self.board[i][2]
                && self.board[i][0].is_some()
            {
                return self.board[i][0];
            }
            if self.board[0][i] == self.board[1][i]
                && self.board[1][i] == self.board[2][i]
                && self.board[0][i].is_some()
            {
                return self.board[0][i];
            }
        }
        if self.board[0][0] == self.board[1][1]
            && self.board[1][1] == self.board[2][2]
            && self.board[1][1].is_some()
        {
            return self.board[1][1];
        }
        if self.board[0][2] == self.board[1][1]
            && self.board[1][1] == self.board[2][0]
            && self.board[1][1].is_some()
        {
            return self.board[1][1];
        }
        None
    }

    fn evaluate(&self) -> i32 {
        match self.winner() {
            Some(true) => 10,
            Some(false) => -10,
            None => 0,
        }
    }

    fn print(&self) {
        for row in &self.board {
            for cell in row {
                print!(
                    "{} ",
                    match cell {
                        Some(true) => 'X',
                        Some(false) => 'O',
                        None => '.',
                    }
                );
            }
            println!();
        }
    }
}

/// Alpha-Beta Pruning algorithm
fn alpha_beta(state: &TicTacToe, mut alpha: i32, mut beta: i32, is_maximizing: bool) -> i32 {
    if state.is_terminal() {
        return state.evaluate();
    }

    if is_maximizing {
        let mut value = i32::MIN;
        for m in state.get_moves() {
            value = value.max(alpha_beta(&state.apply(m), alpha, beta, false));
            alpha = alpha.max(value);
            if alpha >= beta {
                break; // β cutoff
            }
        }
        value
    } else {
        let mut value = i32::MAX;
        for m in state.get_moves() {
            value = value.min(alpha_beta(&state.apply(m), alpha, beta, true));
            beta = beta.min(value);
            if alpha >= beta {
                break; // α cutoff
            }
        }
        value
    }
}

/// Alpha-Beta with node counting for comparison
fn alpha_beta_with_count(
    state: &TicTacToe,
    mut alpha: i32,
    mut beta: i32,
    is_max: bool,
) -> (i32, usize) {
    if state.is_terminal() {
        return (state.evaluate(), 1);
    }

    let mut total_nodes = 1;

    if is_max {
        let mut value = i32::MIN;
        for m in state.get_moves() {
            let (child_val, nodes) = alpha_beta_with_count(&state.apply(m), alpha, beta, false);
            total_nodes += nodes;
            value = value.max(child_val);
            alpha = alpha.max(value);
            if alpha >= beta {
                break;
            }
        }
        (value, total_nodes)
    } else {
        let mut value = i32::MAX;
        for m in state.get_moves() {
            let (child_val, nodes) = alpha_beta_with_count(&state.apply(m), alpha, beta, true);
            total_nodes += nodes;
            value = value.min(child_val);
            beta = beta.min(value);
            if alpha >= beta {
                break;
            }
        }
        (value, total_nodes)
    }
}

/// Minimax with node counting
fn minimax_with_count(state: &TicTacToe, is_max: bool) -> (i32, usize) {
    if state.is_terminal() {
        return (state.evaluate(), 1);
    }

    let mut total_nodes = 1;

    if is_max {
        let mut value = i32::MIN;
        for m in state.get_moves() {
            let (child_val, nodes) = minimax_with_count(&state.apply(m), false);
            total_nodes += nodes;
            value = value.max(child_val);
        }
        (value, total_nodes)
    } else {
        let mut value = i32::MAX;
        for m in state.get_moves() {
            let (child_val, nodes) = minimax_with_count(&state.apply(m), true);
            total_nodes += nodes;
            value = value.min(child_val);
        }
        (value, total_nodes)
    }
}

/// Find best move with Alpha-Beta
fn alpha_beta_best_move(state: &TicTacToe, is_max: bool) -> (Option<(usize, usize)>, i32) {
    let mut best_move = None;
    let mut alpha = i32::MIN;
    let beta = i32::MAX;

    if is_max {
        for m in state.get_moves() {
            let value = alpha_beta(&state.apply(m), alpha, beta, false);
            if value > alpha {
                alpha = value;
                best_move = Some(m);
            }
        }
        (best_move, alpha)
    } else {
        let mut best = i32::MAX;
        for m in state.get_moves() {
            let value = alpha_beta(&state.apply(m), alpha, beta, true);
            if value < best {
                best = value;
                best_move = Some(m);
            }
        }
        (best_move, best)
    }
}

/// Play full game with Alpha-Beta
fn play_alpha_beta_game() {
    let mut game = TicTacToe::new();
    let mut moves = 0;

    while !game.is_terminal() {
        let (best, _) = alpha_beta_best_move(&game, game.x_turn);
        if let Some((r, c)) = best {
            println!(
                "Move {}: {} at ({}, {})",
                moves + 1,
                if game.x_turn { 'X' } else { 'O' },
                r,
                c
            );
            game.make_move(r, c);
            moves += 1;
        }
    }

    println!("\nFinal:");
    game.print();
    match game.winner() {
        Some(true) => println!("X wins!"),
        Some(false) => println!("O wins!"),
        None => println!("Draw!"),
    }
}

/// Alpha-Beta with depth limit and heuristic evaluation
fn alpha_beta_depth_limited(
    state: &TicTacToe,
    depth: usize,
    mut alpha: i32,
    mut beta: i32,
    is_max: bool,
) -> i32 {
    if depth == 0 || state.is_terminal() {
        return state.evaluate();
    }

    if is_max {
        let mut value = i32::MIN;
        for m in state.get_moves() {
            value = value.max(alpha_beta_depth_limited(
                &state.apply(m),
                depth - 1,
                alpha,
                beta,
                false,
            ));
            alpha = alpha.max(value);
            if alpha >= beta {
                break;
            }
        }
        value
    } else {
        let mut value = i32::MAX;
        for m in state.get_moves() {
            value = value.min(alpha_beta_depth_limited(
                &state.apply(m),
                depth - 1,
                alpha,
                beta,
                true,
            ));
            beta = beta.min(value);
            if alpha >= beta {
                break;
            }
        }
        value
    }
}

/// Iterative deepening Alpha-Beta
#[allow(dead_code)]
fn iterative_deepening(
    state: &TicTacToe,
    max_depth: usize,
    is_max: bool,
) -> (Option<(usize, usize)>, i32) {
    let mut best_move = None;
    let mut best_score = if is_max { i32::MIN } else { i32::MAX };

    for depth in 1..=max_depth {
        for m in state.get_moves() {
            let score =
                alpha_beta_depth_limited(&state.apply(m), depth, i32::MIN, i32::MAX, !is_max);
            if is_max && score > best_score {
                best_score = score;
                best_move = Some(m);
            } else if !is_max && score < best_score {
                best_score = score;
                best_move = Some(m);
            }
        }
    }

    (best_move, best_score)
}

/// Move ordering for better pruning
#[allow(dead_code)]
fn ordered_moves(state: &TicTacToe) -> Vec<(usize, usize)> {
    let mut moves = state.get_moves();
    // Prioritize center, then corners, then edges
    moves.sort_by_key(|&(r, c)| {
        match (r, c) {
            (1, 1) => 0,                            // Center
            (0, 0) | (0, 2) | (2, 0) | (2, 2) => 1, // Corners
            _ => 2,                                 // Edges
        }
    });
    moves
}
