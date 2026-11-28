//! BT10-040 Achillesmon（アキレウスモン） — Yellow Digimon, Lv.6, DP 11000, play cost 12, Mega, [Beastkin],
//! Virus.
//! Digivolve: Yellow Lv.5: Cost 3 / Green Lv.5: Cost 3 (two single-colour OR lines).
//! Effect: [When Digivolving] If you have 2 or fewer security cards, ＜Recovery +1 (Deck)＞. (Place the
//!         top card of your deck on top of your security stack.)
//!         [When Attacking][Once Per Turn] If you have 3 or more security cards, 1 of your opponent's
//!         Digimon gets -5000 DP for the turn. If you have 3 or fewer security cards, gain 2 memory.
//! Inherited: (none)
//! Security: (none)
//!
//! - digivolve: two single-colour OR `DigivolveReq` lines (Yellow-Lv.5 / Green-Lv.5, both cost 3).
//! - effect[0] `[When Digivolving]`: ≤2 security → `Op::ToSecurityFromDeck(1)`.
//! - effect[1] `[When Attacking][Once Per Turn]`: TWO independent threshold clauses read in card order from the current
//!   security count (Q1959: at exactly 3, BOTH the ≥3 -5000 DP debuff AND the ≤3 gain-2
//!   fire). The -5000 is a mandatory 1-target pick (skipped on an empty board); the gain is unconditional.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt10_040::DEBUFF_TARGET;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    if ctx.game.security_len(ctx.controller) <= 2 {
        return Ok(Outcome::Sequence(vec![Op::ToSecurityFromDeck {
            player: ctx.controller,
            n: 1,
        }]));
    }
    Ok(Outcome::Nothing)
}

fn when_attacking(ctx: &Ctx) -> RunResult {
    let security = ctx.game.security_len(ctx.controller);
    let mut ops = Vec::new();
    // "If you have 3 or more security cards, 1 opp Digimon gets -5000 DP for the turn" (mandatory pick).
    if security >= 3
        && let Some(iid) =
            ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_TARGET)?
    {
        ops.push(Op::ModifyDp {
            iid,
            delta: -5000,
            duration: Duration::ThisTurn,
        });
    }
    if ops.is_empty() {
        gain_after_dp(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, move |ctx, _| {
            gain_after_dp(ctx)
        }))
    }
}

fn gain_after_dp(ctx: &Ctx) -> RunResult {
    if ctx.game.security_len(ctx.controller) <= 3 {
        Ok(Outcome::Sequence(vec![Op::GainMemory {
            player: ctx.controller,
            delta: 2,
        }]))
    } else {
        Ok(Outcome::Nothing)
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT10-040",
    name: "アキレウスモン",
    card_type: CardType::Digimon,
    // One colour, off the printed card. The two-colour digivolve requirement below is a
    // CHOICE of source colour, not part of this card's own identity; folding it in here made
    // the card answer yes to the wrong colour reads.
    colors: &[Color::Yellow],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::BEASTKIN],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] If you have 2 or fewer security cards, ＜Recovery +1 (Deck)＞. (Place the top card of your deck on top of your security stack.)",
                "【進化時】自分のセキュリティが2枚以下のとき、≪リカバリー+1《デッキ》≫（自分のデッキの上からカードを1枚セキュリティの上に置く）。",
                "【進化時】我方安全區有2張卡片以下時，《復活+1《卡組》》（從我方卡組最上面取1張卡片放在安全區上）。",
                "【进化时】当我方持有的安防卡牌不多于2张时，《恢复+1〈卡组〉》（将我方卡组最上方的1张卡牌置于安防区最上方）。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking][Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking][Once Per Turn] If you have 3 or more security cards, 1 of your opponent's Digimon gets -5000 DP for the turn. If you have 3 or fewer security cards, gain 2 memory.",
                "【アタック時】[ターンに1回]自分のセキュリティが3枚以上のとき、このターンの間、相手のデジモン1体のDPを-5000。自分のセキュリティが3枚以下のとき、メモリー+2。",
                "【攻擊時】［每回合1次］我方安全區有3張卡片以上時，在這個回合，對方1隻數碼寶貝的DP值-5000。我方安全區有3張卡片以下時，記憶體+2。",
                "【攻击时】[每回合1次]当我方持有3张或更多的安防卡牌时，本回合中，对方1只数码宝贝的DP-5000。当我方持有的安防卡牌不多于3张时，内存值+2。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| when_attacking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC5: CardDef = CardDef {
        number: "T-SRC5",
        name: "Src5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving] with ≤2 security → ＜Recovery +1 (Deck)＞.
    #[test]
    fn when_digivolving_recovers_with_low_security() {
        let reg = Registry::new(vec![&CARD, &SRC5, &SEC, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle = vec![inst(1, &["T-SRC5"])];
        g.players[0].hand = vec!["BT10-040".into()];
        g.players[0].deck = vec!["T-FOE".into(), "T-SEC".into()]; // §8-1-3 draw + recovery source
        g.players[0].security = vec!["T-SEC".into()]; // 1 security ≤ 2
        let sec_before = 1;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            e.committed().players[0].security.len(),
            sec_before + 1,
            "＜Recovery +1＞ added a security card"
        );
    }

    // [When Attacking] at exactly 3 security: BOTH the -5000 debuff AND gain 2 memory fire (Q1959).
    #[test]
    fn when_attacking_at_three_security_fires_both() {
        let reg = Registry::new(vec![&CARD, &SRC5, &SEC, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle = vec![inst(1, &["T-SRC5", "BT10-040"])]; // Achillesmon on top (its [When Attacking] is a top-box effect)
        g.players[0].security = vec!["T-SEC".into(), "T-SEC".into(), "T-SEC".into()]; // exactly 3
        g.players[1].battle = vec![inst(20, &["T-FOE"])]; // 8000 → debuff to 3000
        g.players[1].security = vec!["T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 20),
            3000,
            "8000 - 5000 (≥3 security clause)"
        );
        assert_eq!(
            c.memory, 2,
            "gain 2 memory (≤3 security clause) — both fired at exactly 3"
        );
    }

    // [When Attacking] at 5 security: only the -5000 debuff (≥3 true, ≤3 false → no memory gain).
    #[test]
    fn when_attacking_high_security_only_debuffs() {
        let reg = Registry::new(vec![&CARD, &SRC5, &SEC, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle = vec![inst(1, &["T-SRC5", "BT10-040"])]; // Achillesmon on top
        g.players[0].security = vec!["T-SEC".into(); 5]; // 5 ≥ 3, NOT ≤ 3
        g.players[1].battle = vec![inst(20, &["T-FOE"])];
        g.players[1].security = vec!["T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert_eq!(crate::effective_dp(c, &reg, 20), 3000, "debuffed");
        assert_eq!(c.memory, 0, "no memory gain at 5 security (≤3 false)");
    }

    // [When Attacking] at 1 security: only the memory gain (≤3 true, ≥3 false → no debuff prompt).
    #[test]
    fn when_attacking_low_security_only_gains_memory() {
        let reg = Registry::new(vec![&CARD, &SRC5, &SEC, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle = vec![inst(1, &["T-SRC5", "BT10-040"])]; // Achillesmon on top
        g.players[0].security = vec!["T-SEC".into()]; // 1 ≤ 3, NOT ≥ 3
        g.players[1].battle = vec![inst(20, &["T-FOE"])];
        g.players[1].security = vec!["T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        let mut digimon_picks = 0;
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => {
                    digimon_picks += 1;
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert_eq!(digimon_picks, 0, "no -5000 prompt at 1 security (≥3 false)");
        assert_eq!(c.memory, 2, "gained 2 memory (≤3 true)");
        assert_eq!(crate::effective_dp(c, &reg, 20), 8000, "unchanged");
    }
}
