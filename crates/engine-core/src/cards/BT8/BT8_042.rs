//! BT8-042 Shakkoumon（シャッコウモン） — Yellow/Blue Digimon, Lv.5, DP 8000, play cost 8, Ultimate, [Mutant], Free.
//! Digivolve: Yellow/Blue Lv.4: Cost 4.
//! Special Digivolution Condition: [DNA Digivolve] 0 from yellow Lv.4 + blue Lv.4.
//!   Digivolve unsuspended with the 2 specified Digimon stacked on top of each other.
//! Effect: [When Digivolving] If you have 5 or fewer security cards, ＜Recovery +1 (Deck)＞. (Place
//!         the top card of your deck on top of your security stack.) Then, when DNA digivolving,
//!         return 1 of your opponent's Digimon whose level is less than or equal to the number of
//!         cards in your security stack to its owner's hand.
//! Inherited: [When Attacking] 1 of your opponent's Digimon gets -3000 DP for the turn.
//! Security: (none)
//!
//! References: §8-1, §8-1-2-1, §8-2.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt8_042::DEBUFF_TARGET;
use crate::decision::prompt::catalog::bt8_042::RETURN_PICK;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let mut ops = Vec::new();
    // Clause 1: "If you have 5 or fewer security cards, ＜Recovery +1 (Deck)＞."
    let sec_now = ctx.game.security_len(p);
    if sec_now <= 5 {
        ops.push(Op::ToSecurityFromDeck { player: p, n: 1 });
    }
    if ops.is_empty() {
        return_after_recovery(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| {
            return_after_recovery(ctx)
        }))
    }
}

fn return_after_recovery(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    // Clause 2: "Then, WHEN DNA DIGIVOLVING, return 1 opponent Digimon whose level ≤ (post-Recovery)
    // security count to its owner's hand."
    if matches!(ctx.event.clone(), Event::Digivolved { dna: true, .. }) {
        // The security count READ AFTER the Recovery (the recovered card counts — "Then" sequences).
        let cap = ctx.game.security_len(ctx.controller);
        let cands: Vec<Iid> = ctx
            .all_digimons(Filter::opponent_digimon())
            .into_iter()
            .filter(|iid| {
                // Ruling 57 invariant A (§2-9-2 / Q2807): a LEVEL-LESS Digimon is outside the
                // level continuum — "level ≤ N" never selects it (it is not level 0).
                top_card_def(ctx.game, ctx.registry, iid)
                    .is_some_and(|d| u8::try_from(cap).is_ok_and(|cap| d.is_level_at_most(cap)))
            })
            .collect();
        if !cands.is_empty()
            && let Some(iid) = ctx
                .pick_from_iids_prompt(cands, 1, 1, &RETURN_PICK)?
                .first()
                .cloned()
        {
            ops.push(Op::ReturnToHand { iid });
        }
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_TARGET)? {
            Some(iid) => Outcome::Sequence(vec![Op::ModifyDp {
                iid,
                delta: -3000,
                duration: Duration::ThisTurn,
            }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT8-042",
    name: "シャッコウモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Blue],
    attribute: Attribute::Free,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    // oracle: "YellowBlue 4 from Lv.4" — a Lv.4 source of EITHER colour (§8-1-2-1 OR).
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 4,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 4,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    dna: &[DnaReq {
        left: DnaSourceSpec {
            color: Some(Color::Yellow),
            level: Some(4),
        },
        right: DnaSourceSpec {
            color: Some(Color::Blue),
            level: Some(4),
        },
        cost: 0,
    }],
    traits: &[crate::TypeTrait::MUTANT],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] 1 of your opponent's Digimon gets -3000 DP for the turn.",
                "【アタック時】このターンの間、相手のデジモン1体をDP-3000。",
                "【攻擊時】此回合內，對方1隻數碼寶貝的DP值-3000。",
                "【攻击时】本回合中，对方1只数码宝贝的DP-3000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] If you have 5 or fewer security cards, ＜Recovery +1 (Deck)＞. (Place the top card of your deck on top of your security stack.) Then, when DNA digivolving, return 1 of your opponent's Digimon whose level is less than or equal to the number of cards in your security stack to its owner's hand.",
                "【進化時】自分のセキュリティが5枚以下のとき、≪リカバリー+1《デッキ》≫（自分のデッキの上からカードを1枚セキュリティの上に置く）。その後、ジョグレス進化していたとき、自分のセキュリティの枚数以下のLv.の相手のデジモン1体を手札に戻す。",
                "【進化時】我方的安全區有5張卡片以下時，《復活+1《卡組》》（從我方卡組最上面取1張卡片放在安全區上）。之後，合體進化時，將對方1隻Lv.低於我方安全區張數的數碼寶貝放回手牌。",
                "【进化时】当我方持有的安防卡牌不多于5张时，《恢复+1〈卡组〉》（将我方卡组最上方的1张卡牌置于安防区最上方）。此后，当进行了合步进化时，将对方1只等级不高于我方安防卡牌张数的数码宝贝放回到其手牌中。",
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
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_when_attacking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static YELLOW4: CardDef = CardDef {
        number: "T-Y4",
        name: "Yellow4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BLUE4: CardDef = CardDef {
        number: "T-B4",
        name: "Blue4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FOE3: CardDef = CardDef {
        number: "T-F3",
        name: "Foe3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE6: CardDef = CardDef {
        number: "T-F6",
        name: "Foe6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static CARRIER: CardDef = CardDef {
        number: "T-CARRY",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Actual Recovery raises security from 3 to 4 before the return selection.
    #[test]
    fn dna_recovers_then_returns_within_security_cap() {
        let reg = Registry::new(vec![&CARD, &YELLOW4, &BLUE4, &FOE3, &FOE6, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 100; // the DNA-merged instance must not reuse a source iid
        g.players[0].battle.push(inst(1, &["T-Y4"])); // yellow Lv.4 source
        g.players[0].battle.push(inst(2, &["T-B4"])); // blue Lv.4 source
        g.players[0].hand = vec!["BT8-042".into()];
        // Security starts at 3; Recovery (≤5) adds 1 → post-Recovery count = 4 → cap 4.
        g.players[0].security = vec![SecCard::down("T-FILL".into()); 3];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()]; // §8-2-3 draw + Recovery
        g.players[1].battle.push(inst(10, &["T-F3"])); // Lv.3 ≤ 4 → returnable
        g.players[1].battle.push(inst(11, &["T-F6"])); // Lv.6 > 4 → NOT returnable
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [1, 2],
        });
        assert_eq!(
            e.game().players[0].security.len(),
            4,
            "actual recovery precedes return selection"
        );
        // The return pick: only the Lv.3 foe is a candidate (cap 4 after Recovery).
        assert_eq!(r, StepResult::AwaitDecision);
        match e.decision().map(|d| &d.kind) {
            Some(DecisionKind::ChooseDigimon { options, .. }) => {
                assert!(
                    options.contains(&10) && !options.contains(&11),
                    "Lv.3 ≤ 4 returnable, Lv.6 not"
                );
            }
            other => panic!("expected ChooseDigimon, got {other:?}"),
        }
        r = e.answer_choice(Answer::Iids(vec![10]));
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            4,
            "Recovery +1 fired (started at 3)"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "Lv.3 foe returned"
        );
        assert!(
            c.players[1]
                .hand
                .iter()
                .any(|card| card.number() == &"T-F3".to_string()),
            "returned to its owner's hand"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "Lv.6 foe untouched"
        );
    }

    // Synthetic initial security-add lock: actual 3 security must not offer a Lv.4 return.
    #[test]
    fn failed_recovery_keeps_actual_return_cap() {
        let reg = Registry::new(vec![&CARD, &YELLOW4, &BLUE4, &FOE3, &FILLER]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 100;
        g.no_effect_security_adds_for = Some(0);
        g.players[0].battle.push(inst(1, &[YELLOW4.number]));
        g.players[0].battle.push(inst(2, &[BLUE4.number]));
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].security = vec![SecCard::down(FILLER.number.into()); 3];
        g.players[0].deck = vec![FILLER.number.into(); 2];
        g.players[1].battle.push(inst(10, &[FOE3.number]));
        g.players[1].battle.push(inst(11, &[YELLOW4.number]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::DnaDigivolve {
                player: 0,
                hand_idx: 0,
                sources: [1, 2]
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.game().players[0].security.len(), 3);
        match e.decision().unwrap().kind.selection_kind() {
            DecisionKind::ChooseDigimon { options, .. } => assert_eq!(options, &vec![10]),
            other => panic!("expected actual-cap return, got {other:?}"),
        }
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        assert!(
            e.committed().players[1]
                .hand
                .iter()
                .any(|card| card.number() == &FOE3.number.to_string())
        );
        assert!(e.committed().players[1].battle.iter().any(|i| i.iid == 11));
        assert_eq!(e.committed().players[0].deck.len(), 1);
    }

    // A NORMAL (non-DNA) standard digivolve into Shakkoumon (off a yellow+blue Lv.4 source) still
    // does the Recovery (≤5), but the return clause is DNA-gated → NO return.
    #[test]
    fn normal_digivolve_recovers_but_does_not_return() {
        // A two-colour (yellow+blue) Lv.4 source — satisfies the standard "YellowBlue" line.
        static YB4: CardDef = CardDef {
            number: "T-YB4",
            name: "YellowBlue4mon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow, Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &YB4, &FOE3, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-YB4"]));
        g.players[0].hand = vec!["BT8-042".into()];
        g.players[0].security = vec![SecCard::down("T-FILL".into()); 2];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-F3"])); // a Lv.3 that WOULD be returnable on a DNA path
        let mut e = Engine::new(g, &reg);
        // Standard digivolve (cost 4): Recovery fires (≤5), but clause 2 is DNA-gated → no decision.
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::Idle,
            "no return pick on a non-DNA digivolve"
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            3,
            "Recovery +1 still fired (started at 2)"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the foe was NOT returned (non-DNA)"
        );
    }

    // Recovery is gated at ≤5 security: with 6 security, no Recovery; the DNA return still uses the
    // current count (6) as the cap.
    #[test]
    fn no_recovery_above_five_security_but_return_uses_current_count() {
        let reg = Registry::new(vec![&CARD, &YELLOW4, &BLUE4, &FOE6, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["T-Y4"]));
        g.players[0].battle.push(inst(2, &["T-B4"]));
        g.players[0].hand = vec!["BT8-042".into()];
        g.players[0].security = vec![SecCard::down("T-FILL".into()); 6]; // >5 → no Recovery
        g.players[0].deck = vec!["T-FILL".into()]; // §8-2-3 draw only
        g.players[1].battle.push(inst(10, &["T-F6"])); // Lv.6 ≤ 6 → returnable (cap = 6, no Recovery)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [1, 2],
        });
        assert_eq!(r, StepResult::AwaitDecision);
        r = e.answer_choice(Answer::Iids(vec![10]));
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            6,
            "no Recovery above 5 security"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "Lv.6 ≤ 6 returned"
        );
    }

    // Inherited [When Attacking] -3000 DP for the turn.
    #[test]
    fn inherited_attacking_debuffs_3000() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &FOE6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT8-042", "T-CARRY"])); // Shakkoumon under the attacker
        g.players[1].battle.push(inst(20, &["T-F6"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 20),
            8000,
            "11000 - 3000"
        );
    }
}
