//! How regex rules are compiled: one set of all of a domain's patterns finds the rules that
//! match a path, then the first one's own NFA resolves its captures.
//!
//! Both are built from `regex-automata` directly to leave out what the `regex` crate adds per
//! pattern. The anchors make every pattern one-pass, so the `regex` crate built a one-pass DFA
//! for each, 45 KB for `/a/(\d+)/(.*)` and 680 KB with Unicode `\w`: most of the memory of a
//! regex rule. The set reports no captures, and the captures of one short path are cheap on
//! the backtracker, so neither needs it.

use regex_automata::meta;
use regex_automata::nfa::thompson::backtrack::BoundedBacktracker;
use regex_automata::nfa::thompson::pikevm::PikeVM;
use regex_automata::nfa::thompson::{self, NFA, WhichCaptures};
use regex_automata::util::captures::Captures;
use regex_automata::util::syntax;
use regex_automata::{Anchored, Input, MatchKind, PatternID, PatternSet};

/// Why a pattern or a set did not compile.
pub type Error = Box<dyn std::error::Error + Send + Sync>;

/// The largest compiled NFA, of one rule and of a domain's set, as in the `regex` crate.
const SIZE_LIMIT: usize = 10 << 20;
/// Sets with fewer patterns run on the PikeVM alone. It is about as fast for a few patterns,
/// and the lazy DFA's reverse NFA and cache cost more than the patterns themselves.
const LAZY_DFA_FROM: usize = 9;

/// A rule's source as the engine matches it: against the whole path.
fn anchored(source: &str) -> String {
    format!(r"\A(?:{source})\z")
}

fn syntax() -> syntax::Config {
    syntax::Config::new().utf8(true)
}

/// Whether a source is a pattern on its own, so `a)|(b` cannot escape the engine's anchors.
pub fn parses(source: &str) -> bool {
    syntax::parse_with(source, &syntax()).is_ok()
}

/// All regex rules of a domain, in `position` order.
pub struct Set(meta::Regex);

impl Set {
    pub fn compile<'a>(sources: impl ExactSizeIterator<Item = &'a str>) -> Result<Self, Error> {
        let lazy_dfa = sources.len() >= LAZY_DFA_FROM;
        let patterns: Vec<String> = sources.map(anchored).collect();
        let config = meta::Config::new()
            .match_kind(MatchKind::All)
            .which_captures(WhichCaptures::None)
            .utf8_empty(true)
            .nfa_size_limit(Some(SIZE_LIMIT))
            .onepass(false)
            .dfa(false)
            .hybrid(lazy_dfa);
        meta::Builder::new()
            .configure(config)
            .syntax(syntax())
            .build_many(&patterns)
            .map(Self)
            .map_err(Into::into)
    }

    /// The patterns that match the path.
    pub fn matches(&self, path: &str) -> PatternSet {
        let mut matched = PatternSet::new(self.0.pattern_len());
        self.0
            .which_overlapping_matches(&Input::new(path), &mut matched);
        matched
    }
}

/// One rule's pattern with its capture groups.
pub struct Pattern {
    backtrack: BoundedBacktracker,
    /// For paths too long for the backtracker's memory bound.
    pikevm: PikeVM,
}

impl Pattern {
    pub fn compile(source: &str) -> Result<Self, Error> {
        let nfa = NFA::compiler()
            .syntax(syntax())
            .configure(
                thompson::Config::new()
                    .utf8(true)
                    .nfa_size_limit(Some(SIZE_LIMIT)),
            )
            .build(&anchored(source))?;
        Ok(Self {
            backtrack: BoundedBacktracker::new_from_nfa(nfa.clone())?,
            pikevm: PikeVM::new_from_nfa(nfa)?,
        })
    }

    /// The index of a named group.
    pub fn group(&self, name: &str) -> Option<usize> {
        self.pikevm
            .get_nfa()
            .group_info()
            .to_index(PatternID::ZERO, name)
    }

    pub fn captures(&self, path: &str) -> Option<Captures> {
        let input = Input::new(path).anchored(Anchored::Yes);
        let mut captures = self.pikevm.create_captures();
        if path.len() <= self.backtrack.max_haystack_len() {
            let mut cache = self.backtrack.create_cache();
            self.backtrack
                .try_search(&mut cache, &input, &mut captures)
                .expect("the path fits the backtracker");
        } else {
            self.pikevm
                .search(&mut self.pikevm.create_cache(), &input, &mut captures);
        }
        captures.is_match().then_some(captures)
    }
}
