//! Compact matcher for the common regex subset used by POS-tag patterns.
//!
//! LanguageTool POS patterns are short anchored ASCII regexes such as
//! `V.N.*`, `V.[SI].*`, `NN(:UN?)?` or `RG|LOC_ADV`. Compiling each one
//! through the general regex engine costs a full NFA/DFA program and per-match
//! pool choreography. This module parses the common subset into a tiny
//! Thompson NFA over ASCII bytes (<=128 states) and simulates it with u128
//! bitsets. Unsupported Java regex features return None so the caller falls
//! back to the normal regex cache; non-ASCII tags also fall back lazily.

use std::sync::{Arc, OnceLock};

#[derive(Clone, Copy)]
struct CharSet([u64; 2]);

impl CharSet {
    const EMPTY: Self = Self([0, 0]);

    fn set(&mut self, b: u8) {
        let b = b as usize;
        if b < 128 {
            self.0[b / 64] |= 1u64 << (b % 64);
        }
    }

    fn set_range(&mut self, start: u8, end: u8) {
        for b in start..=end {
            self.set(b);
        }
    }

    fn complement(mut self) -> Self {
        self.0[0] = !self.0[0];
        self.0[1] = !self.0[1];
        self
    }

    fn any_except_newline() -> Self {
        let mut s = Self([!0u64, !0u64]);
        s.0[10 / 64] &= !(1u64 << (10 % 64));
        s.0[13 / 64] &= !(1u64 << (13 % 64));
        s
    }

    fn contains(&self, b: u8) -> bool {
        if b < 128 {
            (self.0[(b as usize) / 64] >> ((b as usize) % 64)) & 1 != 0
        } else {
            false
        }
    }
}

#[derive(Clone, Copy)]
struct State {
    eps: [u32; 2],
    eps_len: u8,
    trans: Option<(CharSet, u32)>,
}

impl State {
    fn new() -> Self {
        Self {
            eps: [u32::MAX, u32::MAX],
            eps_len: 0,
            trans: None,
        }
    }
}

struct Builder {
    states: Vec<State>,
}

impl Builder {
    fn new() -> Self {
        Self { states: Vec::new() }
    }

    fn state(&mut self) -> Option<u32> {
        if self.states.len() >= 128 {
            return None;
        }
        let i = self.states.len() as u32;
        self.states.push(State::new());
        Some(i)
    }

    fn eps(&mut self, from: u32, to: u32) -> Option<()> {
        let s = self.states.get_mut(from as usize)?;
        if s.eps_len >= 2 {
            return None;
        }
        s.eps[s.eps_len as usize] = to;
        s.eps_len += 1;
        Some(())
    }

    fn char_state(&mut self, set: CharSet) -> Option<Frag> {
        let start = self.state()?;
        let end = self.state()?;
        self.states[start as usize].trans = Some((set, end));
        Some(Frag { start, end })
    }
}

struct Frag {
    start: u32,
    end: u32,
}

struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
    depth: usize,
}

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn next(&mut self) -> Option<u8> {
        let b = self.peek()?;
        self.pos += 1;
        Some(b)
    }

    /// Parse alternation; returns None for unsupported syntax.
    fn alt(&mut self, b: &mut Builder) -> Option<Frag> {
        let mut frags = vec![self.concat(b)?];
        while self.peek() == Some(b'|') {
            self.pos += 1;
            frags.push(self.concat(b)?);
        }
        let mut acc = frags.remove(0);
        for rhs in frags {
            acc = self.alt_pair(b, acc, rhs)?;
        }
        Some(acc)
    }

    fn alt_pair(&mut self, b: &mut Builder, lhs: Frag, rhs: Frag) -> Option<Frag> {
        let start = b.state()?;
        let end = b.state()?;
        b.eps(start, lhs.start)?;
        b.eps(start, rhs.start)?;
        b.eps(lhs.end, end)?;
        b.eps(rhs.end, end)?;
        Some(Frag { start, end })
    }

    fn concat(&mut self, b: &mut Builder) -> Option<Frag> {
        let mut frag: Option<Frag> = None;
        loop {
            match self.peek() {
                None | Some(b'|') | Some(b')') => break,
                _ => {}
            }
            let atom = self.atom(b)?;
            let atom = self.quantifier(b, atom)?;
            frag = Some(match frag {
                None => atom,
                Some(prev) => {
                    b.eps(prev.end, atom.start)?;
                    Frag {
                        start: prev.start,
                        end: atom.end,
                    }
                }
            });
        }
        frag
    }

    fn atom(&mut self, b: &mut Builder) -> Option<Frag> {
        let c = self.next()?;
        match c {
            b'(' => {
                self.depth += 1;
                if self.depth > 32 {
                    return None;
                }
                if self.peek() == Some(b'?') {
                    self.pos += 1;
                    if self.next()? != b':' {
                        return None;
                    }
                }
                let inner = self.alt(b)?;
                if self.next()? != b')' {
                    return None;
                }
                self.depth -= 1;
                Some(inner)
            }
            b'[' => {
                let set = self.class()?;
                b.char_state(set)
            }
            b'.' => b.char_state(CharSet::any_except_newline()),
            b'\\' => {
                let escaped = self.next()?;
                if escaped.is_ascii_alphanumeric() {
                    return None;
                }
                if escaped >= 128 {
                    return None;
                }
                let mut set = CharSet::EMPTY;
                set.set(escaped);
                b.char_state(set)
            }
            b'^' | b'$' => None,
            b'{' | b'}' | b'+' | b'?' | b'*' | b']' => None,
            c if c >= 128 => None,
            c => {
                let mut set = CharSet::EMPTY;
                set.set(c);
                b.char_state(set)
            }
        }
    }

    fn quantifier(&mut self, b: &mut Builder, frag: Frag) -> Option<Frag> {
        match self.peek() {
            Some(b'?') => {
                self.pos += 1;
                if matches!(self.peek(), Some(b'?' | b'+' | b'*' | b'{')) {
                    return None;
                }
                self.optional(b, frag)
            }
            Some(b'*') => {
                self.pos += 1;
                if matches!(self.peek(), Some(b'?' | b'+' | b'*' | b'{')) {
                    return None;
                }
                self.star(b, frag)
            }
            Some(b'+') => {
                self.pos += 1;
                if matches!(self.peek(), Some(b'?' | b'+' | b'*' | b'{')) {
                    return None;
                }
                self.plus(b, frag)
            }
            Some(b'{') => None,
            _ => Some(frag),
        }
    }

    fn optional(&mut self, b: &mut Builder, inner: Frag) -> Option<Frag> {
        let start = b.state()?;
        let end = b.state()?;
        b.eps(start, inner.start)?;
        b.eps(start, end)?;
        b.eps(inner.end, end)?;
        Some(Frag { start, end })
    }

    fn star(&mut self, b: &mut Builder, inner: Frag) -> Option<Frag> {
        let start = b.state()?;
        let end = b.state()?;
        b.eps(start, inner.start)?;
        b.eps(start, end)?;
        b.eps(inner.end, inner.start)?;
        b.eps(inner.end, end)?;
        Some(Frag { start, end })
    }

    fn plus(&mut self, b: &mut Builder, inner: Frag) -> Option<Frag> {
        let start = b.state()?;
        let end = b.state()?;
        b.eps(start, inner.start)?;
        b.eps(inner.end, inner.start)?;
        b.eps(inner.end, end)?;
        Some(Frag { start, end })
    }

    fn class_char(&mut self) -> Option<u8> {
        let c = self.next()?;
        if c == b'\\' {
            let e = self.next()?;
            if e.is_ascii_alphanumeric() || e >= 128 {
                return None;
            }
            Some(e)
        } else if c >= 128 || c == b']' {
            None
        } else {
            Some(c)
        }
    }

    fn class(&mut self) -> Option<CharSet> {
        let negate = if self.peek() == Some(b'^') {
            self.pos += 1;
            true
        } else {
            false
        };
        let mut set = CharSet::EMPTY;
        let mut any = false;
        loop {
            match self.peek()? {
                b']' => {
                    self.pos += 1;
                    break;
                }
                _ => {
                    let first = self.class_char()?;
                    any = true;
                    if self.peek() == Some(b'-') && self.bytes.get(self.pos + 1) != Some(&b']') {
                        self.pos += 1;
                        let last = self.class_char()?;
                        if last < first {
                            return None;
                        }
                        set.set_range(first, last);
                    } else {
                        set.set(first);
                    }
                }
            }
        }
        if !any {
            return None;
        }
        Some(if negate { set.complement() } else { set })
    }
}

pub struct PosNfa {
    start: u128,
    accept: u128,
    /// Per-state consuming transition: (byte set, epsilon closure of target).
    steps: Vec<Option<(CharSet, u128)>>,
    pattern: String,
    fallback: OnceLock<Option<Arc<super::matcher::TextRegex>>>,
}

impl PosNfa {
    pub fn compile(pattern: &str) -> Option<Self> {
        if pattern.is_empty() || pattern.len() > 512 || !pattern.is_ascii() {
            return None;
        }
        let bytes = pattern.as_bytes();
        // Strip at most one leading ^ and trailing unescaped $: full match is
        // already anchored.
        let mut start = 0;
        let mut end = bytes.len();
        if bytes.first() == Some(&b'^') {
            start += 1;
        }
        if end > start && bytes[end - 1] == b'$' {
            let escaped = end >= 2 && bytes[end - 2] == b'\\';
            if !escaped {
                end -= 1;
            }
        }
        let pat = &bytes[start..end];
        let mut parser = Parser {
            bytes: pat,
            pos: 0,
            depth: 0,
        };
        let mut builder = Builder::new();
        let frag = parser.alt(&mut builder)?;
        if parser.pos != pat.len() {
            return None;
        }
        let n = builder.states.len();
        if n == 0 || n > 128 {
            return None;
        }
        let mut closures = vec![0u128; n];
        for i in 0..n {
            let mut stack = vec![i as u32];
            let mut mask = 0u128;
            while let Some(s) = stack.pop() {
                let bit = 1u128 << s;
                if mask & bit != 0 {
                    continue;
                }
                mask |= bit;
                let st = &builder.states[s as usize];
                for k in 0..st.eps_len as usize {
                    stack.push(st.eps[k]);
                }
            }
            closures[i] = mask;
        }
        let mut steps = Vec::with_capacity(n);
        for st in &builder.states {
            steps.push(st.trans.map(|(set, to)| (set, closures[to as usize])));
        }
        Some(Self {
            start: closures[frag.start as usize],
            accept: 1u128 << frag.end,
            steps,
            pattern: pattern.to_string(),
            fallback: OnceLock::new(),
        })
    }

    pub fn is_match(&self, tag: &str) -> bool {
        if !tag.is_ascii() {
            let re = self.fallback.get_or_init(|| {
                super::matcher::compile_pos_regex_fallback(&self.pattern).ok()
            });
            return re.as_ref().is_some_and(|re| re.is_match(tag));
        }
        let mut active = self.start;
        for &b in tag.as_bytes() {
            if b >= 128 {
                return false;
            }
            let mut next = 0u128;
            let mut bits = active;
            while bits != 0 {
                let idx = bits.trailing_zeros() as usize;
                bits &= bits - 1;
                if let Some((set, target)) = &self.steps[idx] {
                    if set.contains(b) {
                        next |= *target;
                    }
                }
            }
            active = next;
            if active == 0 {
                return false;
            }
        }
        active & self.accept != 0
    }
}
