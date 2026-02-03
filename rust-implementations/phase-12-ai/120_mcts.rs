/// Monte Carlo Tree Search (MCTS) - Used by AlphaGo
/// Balances exploration and exploitation through random simulations
use std::cell::RefCell;
use std::rc::Rc;

fn main() {
    println!("Monte Carlo Tree Search (MCTS)");
    println!("==============================\n");

    let game = TicTacToe::new();

    println!("Running MCTS with 1000 simulations...\n");
    let best_move = mcts(&game, 1000);

    println!("Best move for X: {:?}", best_move);

    // Play a full game
    println!("\n--- MCTS vs MCTS Game ---");
    play_mcts_game(500);
}

/// Tic-Tac-Toe game
#[derive(Clone, Debug)]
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
        new.board[r][c] = Some(new.x_turn);
        new.x_turn = !new.x_turn;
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

    /// Get result from perspective of X player
    fn result(&self) -> f64 {
        match self.winner() {
            Some(true) => 1.0,  // X wins
            Some(false) => 0.0, // O wins
            None => 0.5,        // Draw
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

/// MCTS Node
struct MCTSNode {
    state: TicTacToe,
    parent: Option<Rc<RefCell<MCTSNode>>>,
    children: Vec<Rc<RefCell<MCTSNode>>>,
    move_from_parent: Option<(usize, usize)>,
    visits: usize,
    wins: f64,
    untried_moves: Vec<(usize, usize)>,
}

impl MCTSNode {
    fn new(
        state: TicTacToe,
        parent: Option<Rc<RefCell<MCTSNode>>>,
        move_from: Option<(usize, usize)>,
    ) -> Self {
        let untried = state.get_moves();
        MCTSNode {
            state,
            parent,
            children: Vec::new(),
            move_from_parent: move_from,
            visits: 0,
            wins: 0.0,
            untried_moves: untried,
        }
    }

    /// UCB1 score for node selection
    fn ucb1(&self, parent_visits: usize, c: f64) -> f64 {
        if self.visits == 0 {
            return f64::INFINITY;
        }
        let exploitation = self.wins / self.visits as f64;
        let exploration = c * ((parent_visits as f64).ln() / self.visits as f64).sqrt();
        exploitation + exploration
    }

    fn is_fully_expanded(&self) -> bool {
        self.untried_moves.is_empty()
    }

    fn is_terminal(&self) -> bool {
        self.state.is_terminal()
    }
}

/// Main MCTS algorithm
fn mcts(root_state: &TicTacToe, simulations: usize) -> Option<(usize, usize)> {
    let root = Rc::new(RefCell::new(MCTSNode::new(root_state.clone(), None, None)));

    for i in 0..simulations {
        // 1. Selection
        let mut node = Rc::clone(&root);
        while node.borrow().is_fully_expanded() && !node.borrow().is_terminal() {
            let selected = select_child(&node);
            node = selected;
        }

        // 2. Expansion
        if !node.borrow().is_fully_expanded() && !node.borrow().is_terminal() {
            let child = expand(&node);
            node = child;
        }

        // 3. Simulation (rollout)
        let result = simulate(&node.borrow().state);

        // 4. Backpropagation
        backpropagate(&node, result);

        if (i + 1) % 200 == 0 {
            println!(
                "Simulation {}: Best visits = {}",
                i + 1,
                root.borrow()
                    .children
                    .iter()
                    .map(|c| c.borrow().visits)
                    .max()
                    .unwrap_or(0)
            );
        }
    }

    // Select most visited child
    root.borrow()
        .children
        .iter()
        .max_by_key(|c| c.borrow().visits)
        .and_then(|c| c.borrow().move_from_parent)
}

/// Select child with highest UCB1 score
fn select_child(node: &Rc<RefCell<MCTSNode>>) -> Rc<RefCell<MCTSNode>> {
    let parent_visits = node.borrow().visits;
    let c = 1.414; // Exploration constant

    node.borrow()
        .children
        .iter()
        .max_by(|a, b| {
            a.borrow()
                .ucb1(parent_visits, c)
                .partial_cmp(&b.borrow().ucb1(parent_visits, c))
                .unwrap()
        })
        .cloned()
        .unwrap()
}

/// Expand node by adding a child for an untried move
fn expand(node: &Rc<RefCell<MCTSNode>>) -> Rc<RefCell<MCTSNode>> {
    let move_to_try = {
        let mut node_borrow = node.borrow_mut();
        node_borrow.untried_moves.pop()
    };

    if let Some(m) = move_to_try {
        let new_state = node.borrow().state.apply(m);
        let child = Rc::new(RefCell::new(MCTSNode::new(
            new_state,
            Some(Rc::clone(node)),
            Some(m),
        )));
        node.borrow_mut().children.push(Rc::clone(&child));
        child
    } else {
        Rc::clone(node)
    }
}

/// Simulate random playout from state
fn simulate(state: &TicTacToe) -> f64 {
    let mut current = state.clone();
    let mut move_num = 0;

    while !current.is_terminal() {
        let moves = current.get_moves();
        // Simple deterministic "random" for reproducibility
        let idx = (move_num * 17 + current.board[1][1].map(|b| b as usize).unwrap_or(0) * 31)
            % moves.len();
        current = current.apply(moves[idx]);
        move_num += 1;
    }

    current.result()
}

/// Backpropagate result up the tree
fn backpropagate(node: &Rc<RefCell<MCTSNode>>, result: f64) {
    let mut current = Some(Rc::clone(node));
    let mut depth = 0;

    while let Some(n) = current {
        {
            let mut node_borrow = n.borrow_mut();
            node_borrow.visits += 1;
            // Flip result based on whose turn it was
            let win_value = if depth % 2 == 0 { result } else { 1.0 - result };
            node_borrow.wins += win_value;
        }

        let parent = n.borrow().parent.clone();
        current = parent;
        depth += 1;
    }
}

/// Play MCTS vs MCTS game
fn play_mcts_game(sims_per_move: usize) {
    let mut game = TicTacToe::new();
    let mut moves = 0;

    while !game.is_terminal() {
        let best = mcts(&game, sims_per_move);
        if let Some((r, c)) = best {
            println!(
                "\nMove {}: {} at ({}, {})",
                moves + 1,
                if game.x_turn { 'X' } else { 'O' },
                r,
                c
            );
            game = game.apply((r, c));
            game.print();
            moves += 1;
        } else {
            break;
        }
    }

    println!("\nGame Over!");
    match game.winner() {
        Some(true) => println!("X wins!"),
        Some(false) => println!("O wins!"),
        None => println!("Draw!"),
    }
}

/// UCT variant with RAVE (Rapid Action Value Estimation)
#[allow(dead_code)]
struct RAVENode {
    visits: usize,
    wins: f64,
    rave_visits: usize,
    rave_wins: f64,
}

#[allow(dead_code)]
impl RAVENode {
    fn ucb1_rave(&self, parent_visits: usize, c: f64, b: f64) -> f64 {
        if self.visits == 0 {
            return f64::INFINITY;
        }

        let beta = self.rave_visits as f64
            / (self.visits as f64
                + self.rave_visits as f64
                + 4.0 * b * b * self.visits as f64 * self.rave_visits as f64);

        let exploitation = self.wins / self.visits as f64;
        let rave_value = if self.rave_visits > 0 {
            self.rave_wins / self.rave_visits as f64
        } else {
            0.5
        };
        let exploration = c * ((parent_visits as f64).ln() / self.visits as f64).sqrt();

        (1.0 - beta) * exploitation + beta * rave_value + exploration
    }
}
