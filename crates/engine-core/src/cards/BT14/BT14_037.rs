//! BT14-037 MagnaAngemon ACE（ホーリーエンジェモンACE） — Digimon / Yellow / Lv.5 / DP 8000 / play 4 / digivolve Yellow 3 from
//!   Lv.4 / Ultimate / Vaccine
//! Traits: Archangel
//! [Effect]
//!   {Hand}[Counter] ＜Blast Digivolve＞ (One of your Digimon may digivolve into this card without
//!     paying the cost.)
//!   [On Play][When Digivolving] If you have 5 or fewer security cards, ＜Recovery +1 (Deck)＞. Then,
//!     for the turn, 1 of your opponent's Digimon gets -1000 DP for each card in your security stack.
//!   [Special Rule] ＜Overflow (-3)＞ (When this card would move from the battle area or under a card
//!     to another area, lose 3 memory.)
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q2411 — the -1000-per-security-card applies even with 6+ security cards (no cap; -1000 × the
//!   actual count). Q2412 — the effect targets EXACTLY 1 opponent Digimon (you can't split it).
//!
//! References: §16-26, §2-3-1-4, §4-19.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt14_037::MINUS_PICK;

fn hand_counter_blast(ctx: &Ctx) -> RunResult {
    let sources = ctx.blast_digivolve_sources("BT14-037");
    if sources.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(sources, 0, 1, &BLAST_DIGIVOLVE_PROMPT)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::BlastDigivolve {
        target,
        hand_index: match ctx.activating_hand_idx() {
            Some(index) => index,
            None => return Ok(Outcome::Nothing),
        },
        payment: Payment::WithoutPaying,
    }]))
}

fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    if ctx.game.security_len(ctx.controller) <= 5 {
        return Ok(Outcome::then_sequence(
            vec![Op::ToSecurityFromDeck {
                player: ctx.controller,
                n: 1,
            }],
            |ctx, _| reduce_dp_per_security(ctx),
        ));
    }
    reduce_dp_per_security(ctx)
}

fn reduce_dp_per_security(ctx: &Ctx) -> RunResult {
    let count = ctx.game.security_len(ctx.controller);
    if count == 0 {
        return Ok(Outcome::Nothing);
    }
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &MINUS_PICK)? {
            Some(iid) => Outcome::Sequence(vec![Op::ModifyDp {
                iid,
                delta: -1000 * count as i32,
                duration: Duration::ThisTurn,
            }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT14-037",
    name: "ホーリーエンジェモンACE",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::ARCHANGEL],
    // §2-3-1-4: "ACE" is a name suffix, not part of the card name — match "MagnaAngemon" too.
    also_named: &["ホーリーエンジェモン"],
    properties: &[Property::BlastDigivolve, Property::Overflow(3)],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Hand}[Counter]",
                "［手札］【カウンター】",
                "［手牌］【反擊】",
                "[手牌]【反击】",
            )),
            text: PromptText::new(
                "{Hand}[Counter] ＜Blast Digivolve＞ (One of your Digimon may digivolve into this card without paying the cost.)",
                "［手札］【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる）",
                "［手牌］【反擊】《BLAST進化》（我方數碼寶貝不需耗費消耗值即可進化成這張卡片）",
                "[手牌]【反击】《突风进化》（我方的数码宝贝可以不支付费用进化成此卡牌）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play][When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play][When Digivolving] If you have 5 or fewer security cards, ＜Recovery +1 (Deck)＞. Then, for the turn, 1 of your opponent's Digimon gets -1000 DP for each card in your security stack.",
                "【登場時】【進化時】自分のセキュリティが5枚以下なら、≪リカバリー+1《デッキ》≫。その後、ターン終了まで、相手のデジモン1体を自分のセキュリティ1枚ごとにDP-1000。",
                "【登場時】【進化時】若我方安全區卡片在5張以下，《復活+1《卡組》》。之後，在回合結束前，我方安全區每有1張卡片，對方1隻數碼寶貝的DP值-1000。",
                "【登场时】【进化时】若我方持有的安防卡牌不多于5张，则《恢复+1〈卡组〉》。此后，直到回合结束为止，我方每持有1张安防卡牌，对方1只数码宝贝的DP-1000。",
            ),
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::Counter,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| hand_counter_blast(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    #[test]
    fn icons_and_alias() {
        assert!(CARD.properties.contains(&Property::BlastDigivolve));
        assert!(CARD.properties.contains(&Property::Overflow(3)));
        assert!(crate::test_name_is(&CARD, "ホーリーエンジェモン"));
    }

    // [On Play]: 3 security (≤5) → ＜Recovery +1＞ → 4 security → -4000 DP to one opponent Digimon.
    #[test]
    fn on_play_recovery_then_minus_per_security() {
        let reg = Registry::new(vec![&CARD, &FOE, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT14-037".into()];
        g.players[0].security = vec!["T-SEC".into(), "T-SEC".into(), "T-SEC".into()]; // 3 ≤ 5
        g.players[0].deck = vec!["T-SEC".into()]; // one card for the Recovery
        g.players[1].battle.push(inst(10, &["T-FOE"], false));
        let sec_before = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => {
                    assert_eq!(e.game().players[0].security.len(), 4);
                    assert!(e.game().players[0].deck.is_empty());
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            sec_before + 1,
            "＜Recovery +1＞ added a security card"
        );
        // 4 security after Recovery → -4000 DP: 9000 - 4000 = 5000.
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            5000,
            "-1000 per (4) security cards"
        );
    }

    // [On Play] with 6 security (>5): NO Recovery, but still -6000 (Q2411: no cap).
    #[test]
    fn on_play_over_five_no_recovery_but_full_minus() {
        let reg = Registry::new(vec![&CARD, &FOE, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT14-037".into()];
        g.players[0].security = vec!["T-SEC".into(); 6]; // 6 > 5 → no Recovery
        g.players[0].deck = vec!["T-SEC".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(c.players[0].security.len(), 6, "no Recovery (>5 security)");
        // 6 security → -6000: 9000 - 6000 = 3000 (Q2411: no 6-card cap).
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            3000,
            "-1000 per (6) security cards, no cap"
        );
    }

    static SRC4: CardDef = CardDef {
        number: "T-S4",
        name: "Src4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    // effects[2] [When Digivolving]: digivolving into MagnaAngemon ACE shares the same body.
    #[test]
    fn when_digivolving_recovery_then_minus_per_security() {
        let reg = Registry::new(vec![&CARD, &SRC4, &FOE, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 4;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-S4"], false));
        g.players[0].hand = vec!["BT14-037".into()];
        g.players[0].security = vec!["T-SEC".into(), "T-SEC".into(), "T-SEC".into()];
        g.players[0].deck = vec!["T-SEC".into(), "T-SEC".into()]; // digivolve draw + Recovery
        g.players[1].battle.push(inst(10, &["T-FOE"], false));
        let sec_before = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => {
                    assert_eq!(e.game().players[0].security.len(), 4);
                    assert!(e.game().players[0].deck.is_empty());
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            sec_before + 1,
            "Recovery via the [When Digivolving] box"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            5000,
            "-1000 per (4) security cards"
        );
    }

    // effects[0] {Hand}[Counter] <Blast Digivolve>: blast-digivolve a legal source into ACE for free.
    #[test]
    fn blast_counter_from_hand_during_attack() {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        static ATK37: CardDef = CardDef {
            number: "T-ATK37",
            name: "Atk37mon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC4, &ATK37]);
        g.players[0].battle.push(inst(1, &["T-ATK37"], false));
        let mut src = inst(2, &["T-S4"], false);
        src.suspended = true;
        g.players[1].battle.push(src);
        g.players[1].hand = vec!["BT14-037".into()];
        g.players[1].deck = vec!["T-S4".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(2)
            }),
            StepResult::AwaitDecision
        );
        // §11-3-1: the counter window IS the declaration — take the only offer.
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0])),
            StepResult::AwaitDecision
        );
        let mut r = e.answer_choice(Answer::Iids(vec![2]));
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseDigimon { options, min, .. } if min > 0 => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let inst2 = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("on field");
        assert_eq!(
            inst2.stack(),
            vec!["T-S4", "BT14-037"],
            "blast-digivolved into MagnaAngemon ACE"
        );
    }

    #[test]
    fn empty_deck_recovery_still_uses_the_actual_existing_security() {
        let reg = Registry::new(vec![&CARD, &FOE, &SEC]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].security = vec![SEC.number.into(); 3];
        g.players[1].battle.push(inst(10, &[FOE.number], false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.game().players[0].security.len(), 3);
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        assert_eq!(crate::effective_dp(e.committed(), &reg, 10), 6000);
    }
}
