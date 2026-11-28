//! BT7-088 Zoe Orimoto（織本泉） — Yellow Tamer, play cost 3.
//! Effect: [Security] Play this card without paying its memory cost.
//!         [On Play] You may search your security stack for 1 card with [Hybrid] or [Ten Warriors] in
//!           its traits, reveal it, and add it to your hand. If you added a card to your hand,
//!           ＜Recovery +1 (Deck)＞. (Place the top card of your deck on top of your security stack.)
//!           Then, shuffle your security stack.
//! Inherited: [Opponent's Turn] All of your Security Digimon get +3000 DP.
//! Security: [Security] Play this card without paying its memory cost.
//!
//! Whole-card ownership: three boxes.
//! - effect[0] `[Security]`: play this Tamer for free (`Op::PlayThisSecurityCard`).
//! - effect[1] `[On Play]`: Q1320 — "It means you can look at all of the cards in your security
//!   stack, without revealing them to your opponent." The look is MANDATORY and precedes the choice;
//!   only the add is optional (`Op::SearchSecurityToHand`, any card type — 「カード」). ＜Recovery +1
//!   (Deck)＞ is gated on a card having ACTUALLY been added; the shuffle is unconditional (Q1321).
//! - inherited `[Opponent's Turn]` (M-BT7 security DP): all of the controller's Security Digimon get
//!   +3000 DP — a `SecurityMod` with `side: SecuritySide::Yours`, `turn: OpponentTurn` (the §13-1-8-3
//!   Security-Digimon battle the bonus protects happens on the opponent's turn when they attack into
//!   your security).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_088::SEARCH_PROMPT;

fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::then_sequence(
        vec![Op::SearchSecurityToHand {
            player: p,
            any_traits: vec!["ハイブリッド体".to_string(), "十闘士".to_string()],
            card_type: None,
            prompt: SEARCH_PROMPT.clone(),
        }],
        |ctx, applied| {
            let p = ctx.controller;
            let mut ops = Vec::new();
            if applied.took_effect(0) {
                ops.push(Op::ToSecurityFromDeck { player: p, n: 1 }); // ＜Recovery +1 (Deck)＞
            }
            ops.push(Op::ShuffleSecurity { player: p });
            Ok(Outcome::Sequence(ops))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT7-088",
    name: "織本泉",
    card_type: CardType::Tamer,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(3),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[0],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying its memory cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] You may search your security stack for 1 card with [Hybrid] or [Ten Warriors] in its traits, reveal it, and add it to your hand. If you added a card to your hand, ＜Recovery +1 (Deck)＞. (Place the top card of your deck on top of your security stack.) Then, shuffle your security stack.",
                "【登場時】自分のセキュリティの内容を全て確認して、その中の特徴に「ハイブリッド体」か「十闘士」を持つカード1枚をオープンして手札に加えられる。加えたとき、≪リカバリー+1《デッキ》≫（自分はデッキの上からカードを1枚セキュリティの上に置く）。その後、自分のセキュリティをシャッフルする。",
                "【登場時】確認我方安全區卡片全部的內容後，翻開其中1張擁有「混合體」或「十鬥士」特徵的數碼寶貝卡，將其加入手牌。加入時，《復活+1《卡組》》（從我方卡組最上面取1張卡片放在安全區上）。之後，將我方的安全區卡片洗牌。",
                "【登场时】确认我方所有安防卡牌的内容，可以翻开其中1张拥有“混合体”或“十斗士”特征的卡牌并加入手牌。当加入时，《恢复+1〈卡组〉》（将我方卡组最上方的1张卡牌置于安防区最上方）。此后，将我方的安防卡牌进行洗牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play(ctx),
            },
        ),
    ],
    // Inherited [Opponent's Turn]: all of YOUR Security Digimon get +3000 DP.
    security_mods: &[SecurityMod {
        active_at: ActiveAt::Inherited,
        turn: TurnScope::OpponentTurn,
        side: SecuritySide::Yours,
        apply: |_| 3000,
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HYBRID: CardDef = CardDef {
        number: "T-HYB",
        name: "Hybridmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[],
        form: Form::Hybrid,
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static DECKCARD: CardDef = CardDef {
        number: "T-DK",
        name: "Deckmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Security Digimon to verify the inherited +3000 (a Lv.3 in the security stack).
    static SECDIGI: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    // A Digimon to bury Zoe under (so the inherited [Opponent's Turn] security bonus is live).
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        inst(iid, &[card])
    }

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: opt in, add the [Hybrid] card from security to hand, ＜Recovery +1＞, then shuffle.
    #[test]
    fn searches_adds_hybrid_and_recovers() {
        let reg = Registry::new(vec![&CARD, &HYBRID, &PLAIN, &DECKCARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 4;
        g.next_iid = 10;
        g.players[0].hand = vec!["BT7-088".into()];
        g.players[0].security = vec!["T-PLN".into(), "T-HYB".into()]; // 1 Hybrid + 1 plain
        g.players[0].deck = vec!["T-DK".into(); 3];
        g.players[1].deck = vec!["T-DK".into(); 3];
        let sec_before = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(options.len(), 1, "only the [Hybrid] card is a candidate");
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-HYB"),
            "the [Hybrid] card was added to hand"
        );
        // Removed 1 (added to hand) + added 1 (Recovery) ⇒ net same count.
        assert_eq!(
            c.players[0].security.len(),
            sec_before,
            "−1 search add, +1 Recovery → net unchanged"
        );
    }

    /// The prompt sequence this search shows: a widened or narrowed candidate list
    /// reshapes it, which a reactive "answer index 0" test cannot see.
    #[test]
    fn the_search_offers_only_hybrid_or_ten_warriors() {
        let reg = Registry::new(vec![&CARD, &HYBRID, &PLAIN, &DECKCARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 4;
        g.next_iid = 10;
        g.players[0].hand = vec!["BT7-088".into()];
        g.players[0].security = vec!["T-PLN".into(), "T-HYB".into()]; // 1 Hybrid + 1 plain
        g.players[0].deck = vec!["T-DK".into(); 3];
        g.players[1].deck = vec!["T-DK".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut prompts: Vec<String> = Vec::new();
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            prompts.push(match &kind {
                DecisionKind::YesNo | DecisionKind::Confirm => "YesNo".to_string(),
                DecisionKind::ChooseCards {
                    options, min, max, ..
                } => format!("Cards{options:?} {min}..{max}"),
                DecisionKind::ChooseDigimon {
                    options, min, max, ..
                } => {
                    format!("Digimon{options:?} {min}..{max}")
                }
                DecisionKind::ChooseMode { labels, .. } => format!("Mode({})", labels.len()),
                other => format!("{other:?}"),
            });
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.iter().take(1).copied().collect()))
                }
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(prompts, ["Cards[\"T-HYB\"] 0..1"]);
    }

    /// Q1320: the look at the whole security stack is owed even when nothing in it can be added —
    /// and the question itself must not leak whether a match is in there.
    #[test]
    fn an_all_miss_security_stack_is_still_shown_to_its_owner() {
        let reg = Registry::new(vec![&CARD, &HYBRID, &PLAIN, &DECKCARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 4;
        g.next_iid = 10;
        g.players[0].hand = vec!["BT7-088".into()];
        g.players[0].security = vec!["T-PLN".into(), "T-PLN".into()]; // no [Hybrid]/[Ten Warriors]
        g.players[0].deck = vec!["T-DK".into(); 3];
        g.players[1].deck = vec!["T-DK".into(); 3];
        let sec_before = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut inspected = 0;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let d = e.decision().expect("decision").clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseCards { options, max, .. } => {
                    assert!(options.is_empty() && max == 0, "nothing addable");
                    assert!(
                        d.prompt.inspection.is_some(),
                        "the owner still sees the whole security stack"
                    );
                    inspected += 1;
                    e.answer_choice(Answer::Indices(vec![]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(inspected, 1, "the mandatory look happened exactly once");
        assert_eq!(
            e.committed().players[0].security.len(),
            sec_before,
            "no Recovery → security size unchanged"
        );
    }

    // Declining the search still shuffles (no Recovery, since nothing was added).
    #[test]
    fn declining_still_shuffles_no_recovery() {
        let reg = Registry::new(vec![&CARD, &HYBRID, &DECKCARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 4;
        g.next_iid = 10;
        g.players[0].hand = vec!["BT7-088".into()];
        g.players[0].security = vec!["T-HYB".into()];
        g.players[0].deck = vec!["T-DK".into(); 3];
        g.players[1].deck = vec!["T-DK".into(); 3];
        let sec_before = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![])), // decline the add
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-HYB"),
            "nothing added"
        );
        assert_eq!(
            c.players[0].security.len(),
            sec_before,
            "no Recovery → security size unchanged"
        );
    }

    // Inherited [Opponent's Turn]: a Security Digimon battling the checker gets +3000 DP. The
    // INHERITED box is live only while Zoe is a digivolution card (buried under a Digimon — Q-style,
    // a Digimon digivolved onto the Tamer), so p0 buries Zoe under a carrier Digimon.
    // p1 (turn player) attacks the player; p0's revealed Security Digimon battles at 2000 + 3000.
    #[test]
    fn inherited_security_digimon_plus_3000_on_opponent_turn() {
        let reg = Registry::new(vec![&CARD, &SECDIGI, &ATTACKER, &CARRIER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn → the [Opponent's Turn] security bonus is live for p0
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 20;
        // p0: a Digimon (CARRIER top) with Zoe buried under it (the inherited security-bonus source)
        // + a Security Digimon in the security stack.
        g.players[0].battle.push(inst(1, &["BT7-088", "T-CAR"]));
        g.players[0].security = vec!["T-SEC".into()]; // 2000-DP Security Digimon
        // p1: an attacker weaker than the boosted Security Digimon (4000 < 2000+3000=5000).
        g.players[1].battle.push(on_field(10, "T-ATK"));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // With +3000 the 2000 Security Digimon battles at 5000 and beats the 4000 attacker → the
        // attacker (iid 10) is deleted and the Security Digimon survives (still in security).
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the 4000 attacker lost to the 5000 (2000+3000) Security Digimon"
        );
    }

    // [Security]: play Zoe for free.
    #[test]
    fn security_plays_zoe_free() {
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 10;
        g.players[1].battle.push(on_field(1, "T-ATK"));
        g.players[0].security = vec!["BT7-088".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT7-088")),
            "Zoe played from security for free"
        );
    }
}
