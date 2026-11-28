mod state;
mod symbol;

use self::state::DMCCombatState;
use self::symbol::{DMCNonterminal, DMCTerminal};
use crate::grammar::{Grammar, InvalidNonterminal, InvalidTerminal};
use crate::production::Production;
use crate::symbol::{Nonterminal, Terminal};

use DMCNonterminal::{S, U, W, X};
use DMCTerminal::{Attack, Launch, Roll, Taunt, Thrust};

/**
 * Here we are mapping the context-free grammar (CFG) to a struct.
 *  → Each terminal has a semantic text so it can be printed.
 *  → Each nonterminal has its productions so it can be used to generate a word.
 *
 * Devil May Cry Grammar:
 * ```text
 *  S → aS | rS | pS | eS | lUS | lU | lWS | lW | aaaa | e
 *  U → e | aU | lUU | lWU
 *  W → aaaa | aW | lUW | lWX
 *  X → lUW | lWX
 *
 *  a = Attack
 *  e = Thrust
 *  l = Launch
 *  r = Roll
 *  p = Taunt
 * ```
 */

pub struct DMCGrammar {
    state: DMCCombatState,
}

macro_rules! production {
    ($symbol:expr; $count:expr) => {
        Production::new(vec![($symbol.symbol()); $count])
    };
    ($($symbol:expr),* $(,)?) => {
        Production::new(vec![$(($symbol.symbol())),*])
    };
}

impl Grammar for DMCGrammar {
    fn handle(&self, terminal: Terminal) -> Result<Self, InvalidTerminal> {
        let state = self.state.handle(terminal)?;
        return Ok(Self::from(state));
    }

    fn semantic(&self, terminal: Terminal) -> Result<String, InvalidTerminal> {
        let terminal = DMCTerminal::from(terminal)?;
        let mut semantic = String::from(format!(
            "{} | Level: {:02} | Attacks: {:02} | ",
            terminal.id(),
            self.state.level(),
            self.state.attacks()
        ));

        semantic.push_str(match terminal {
            Attack => "Hits the enemy with a basic attack.",
            Thrust => "Thrusts to descend or end the combo.",
            Launch => "Launches both fighters up one level.",
            Roll => "Rolls on the ground to dodge a hit.",
            Taunt => "Taunts the enemy to build style.",
        });

        return Ok(semantic);
    }

    fn productions(&self, nonterminal: Nonterminal) -> Result<Vec<Production>, InvalidNonterminal> {
        let nonterminal = DMCNonterminal::from(nonterminal)?;

        return Ok(match nonterminal {
            /* S → aS | rS | pS | eS | lUS | lU | lWS | lW | aaaa | e */
            S => vec![
                production![Attack, S],
                production![Roll, S],
                production![Taunt, S],
                production![Thrust, S],
                production![Launch, U, S],
                production![Launch, U],
                production![Launch, W, S],
                production![Launch, W],
                production![Attack; 4],
                production![Thrust],
            ],
            /* U → e | aU | lUU | lWU */
            U => vec![
                production![Thrust],
                production![Attack, U],
                production![Launch, U, U],
                production![Launch, W, U],
            ],
            /* W → aaaa | aW | lUW | lWX */
            W => vec![
                production![Attack; 4],
                production![Attack, W],
                production![Launch, U, W],
                production![Launch, W, X],
            ],
            /* X → lUW | lWX */
            X => vec![production![Launch, U, W], production![Launch, W, X]],
        });
    }
}

impl DMCGrammar {
    pub fn new() -> Self {
        return Self {
            state: DMCCombatState::new(),
        };
    }

    pub fn from(state: DMCCombatState) -> Self {
        return Self { state };
    }
}
