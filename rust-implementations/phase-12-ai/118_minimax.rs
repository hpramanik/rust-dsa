/// Minimax Algorithm - Optimal Game Playing
/// Explores game tree assuming opponent plays optimally

fn main() {
    println!("Minimax Algorithm");
    println!("=================\n");

    // Tic-Tac-Toe demonstration
    let mut game = TicTacToe::new();

    // Play a few moves
    game.make_move(0, 0); // X at center would be (1,1), let's start corner
    game.make_move(1, 1); // O at center

    println!("Current Board:");
    game.print();

    println!("\nComputing best move for X using Minimax...");
    let (best_move, score) = minimax_best_move(&game, true);
    println!("Best move: {:?}, Score: {}", best_move, score);

    if let Some((r, c)) = best_move {
        game.make_move(r, c);
        println!("\nAfter best move:");
        game.print();
    }

    // Full game with Minimax
    println!("\n--- Full Game: Minimax vs Minimax ---");
    play_minimax_game();
}

/// Tic-Tac-Toe game state
#[derive(Clone)]
struct TicTacToe {
    board: [[Option<bool>; 3]; 3], // None=empty, Some(true)=X, Some(false)=O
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

    fn apply(&self, (row, col): (usize, usize)) -> Self {
        let mut new_game = self.clone();
        new_game.make_move(row, col);
        new_game
    }

    fn is_terminal(&self) -> bool {
        self.winner().is_some() || self.get_moves().is_empty()
    }

    fn winner(&self) -> Option<bool> {
        // Check rows and columns
        for i in 0..3 {
            if self.board[i][0] == self.board[i][1] && self.board[i][1] == self.board[i][2] {
                if let Some(player) = self.board[i][0] {
                    return Some(player);
                }
            }
            if self.board[0][i] == self.board[1][i] && self.board[1][i] == self.board[2][i] {
                if let Some(player) = self.board[0][i] {
                    return Some(player);
                }
            }
        }
        // Check diagonals
        if self.board[0][0] == self.board[1][1] && self.board[1][1] == self.board[2][2] {
            if let Some(player) = self.board[1][1] {
                return Some(player);
            }
        }
        if self.board[0][2] == self.board[1][1] && self.board[1][1] == self.board[2][0] {
            if let Some(player) = self.board[1][1] {
                return Some(player);
            }
        }
        None
    }

    fn evaluate(&self) -> i32 {
        match self.winner() {
            Some(true) => 1,   // X wins
            Some(false) => -1, // O wins
            None => 0,         // Draw or ongoing
        }
    }

    fn print(&self) {
        for row in &self.board {
            for cell in row {
                let c = match cell {
                    Some(true) => 'X',
                    Some(false) => 'O',
                    None => '.',
                };
                print!("{} ", c);
            }
            println!();
        }
    }
}

/// Minimax algorithm
fn minimax(state: &TicTacToe, is_maximizing: bool) -> i32 {
    if state.is_terminal() {
        return state.evaluate();
    }

    let moves = state.get_moves();

    if is_maximizing {
        let mut best = i32::MIN;
        for m in moves {
            let new_state = state.apply(m);
            best = best.max(minimax(&new_state, false));
        }
        best
    } else {
        let mut best = i32::MAX;
        for m in moves {
            let new_state = state.apply(m);
            best = best.min(minimax(&new_state, true));
        }
        best
    }
}

/// Find best move using Minimax
fn minimax_best_move(state: &TicTacToe, is_maximizing: bool) -> (Option<(usize, usize)>, i32) {
    let moves = state.get_moves();
    if moves.is_empty() {
        return (None, state.evaluate());
    }

    let mut best_move = None;
    let mut best_score = if is_maximizing { i32::MIN } else { i32::MAX };

    for m in moves {
        let new_state = state.apply(m);
        let score = minimax(&new_state, !is_maximizing);

        if is_maximizing && score > best_score {
            best_score = score;
            best_move = Some(m);
        } else if !is_maximizing && score < best_score {
            best_score = score;
            best_move = Some(m);
        }
    }

    (best_move, best_score)
}

/// Play a complete game with Minimax on both sides
fn play_minimax_game() {
    let mut game = TicTacToe::new();
    let mut move_count = 0;

    while !game.is_terminal() {
        let is_max = game.x_turn;
        let (best_move, _) = minimax_best_move(&game, is_max);

        if let Some((r, c)) = best_move {
            let player = if game.x_turn { 'X' } else { 'O' };
            println!(
                "Move {}: {} plays at ({}, {})",
                move_count + 1,
                player,
                r,
                c
            );
            game.make_move(r, c);
            move_count += 1;
        }
    }

    println!("\nFinal Board:");
    game.print();

    match game.winner() {
        Some(true) => println!("Result: X wins!"),
        Some(false) => println!("Result: O wins!"),
        None => println!("Result: Draw!"),
    }
}

/// Negamax variant (cleaner implementation)
#[allow(dead_code)]
fn negamax(state: &TicTacToe, color: i32) -> i32 {
    if state.is_terminal() {
        return color * state.evaluate();
    }

    let mut best = i32::MIN;
    for m in state.get_moves() {
        let new_state = state.apply(m);
        best = best.max(-negamax(&new_state, -color));
    }
    best
}

/// Game trait for generic Minimax
trait Game: Clone {
    type Move: Copy;
    fn get_moves(&self) -> Vec<Self::Move>;
    fn apply(&self, m: Self::Move) -> Self;
    fn is_terminal(&self) -> bool;
    fn evaluate(&self) -> i32;
}

fn generic_minimax<G: Game>(state: &G, depth: usize, is_max: bool) -> i32 {
    if depth == 0 || state.is_terminal() {
        return state.evaluate();
    }

    let moves = state.get_moves();
    if is_max {
        moves
            .iter()
            .map(|&m| generic_minimax(&state.apply(m), depth - 1, false))
            .max()
            .unwrap_or(i32::MIN)
    } else {
        moves
            .iter()
            .map(|&m| generic_minimax(&state.apply(m), depth - 1, true))
            .min()
            .unwrap_or(i32::MAX)
    }
}
