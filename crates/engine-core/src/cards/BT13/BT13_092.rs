//! BT13-092 Ravemon: Burst Mode（レイヴモン：バーストモード） — Digimon / Purple / Lv.7 / DP 15000 / play 15 / Mega / Vaccine / Cyborg
//! Digivolve: Purple Lv.6 cost 5
//! [Special Digivolution Condition] [Burst Digivolve] 0 from [Ravemon] by returning 1 [Keenan Crier]
//!   to hand. At the end of the burst digivolution turn, trash this Digimon's top card.
//! [Effect]
//!   [When Digivolving] Search your opponent's hand, and trash 1 card among it. Then, if they have 7
//!     or fewer cards in their hand, they add the top card of their security stack to the hand.
//!   [When Attacking] By returning 1 Digimon card from your opponent's trash to the bottom of the
//!     deck, delete all of your opponent's Digimon with the same name as that card.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q2336 the search is ONLY used to trash a card from the opp hand (you can't peek the card they
//!   add from security). Q2337 "same name" = the EXACT returned card's name (returning Greymon deletes
//!   only Greymon-named, not MetalGreymon). Q2338 a returned card "also treated as [XX]" deletes BOTH
//!   the same-name AND the [XX]-named opp Digimon. Q2339 the security card added is NOT a §13 check, so
//!   its [Security] effect doesn't activate (a plain hand-add). burst: `BurstReq` + auto EOT top-trash.
//!
//! References: §15-8-3-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_092::RETURN_GATE;
use crate::decision::prompt::catalog::bt13_092::RETURN_PICK;
use crate::decision::prompt::catalog::bt13_092::SEARCH_TRASH_PICK;

// [When Digivolving]: search opp hand, trash 1; if opp hand ≤ 7, they add their top security to hand.
fn when_digivolving_search(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    let mut ops: Vec<Op> = Vec::new();
    if let Some(index) = ctx.search_opponent_hand_prompt(&SEARCH_TRASH_PICK, PickIntent::Choose)? {
        ops.push(Op::TrashFromHand {
            player: opp,
            indices: vec![index],
        });
    }
    if ops.is_empty() {
        // Nothing to trash (an empty opponent hand): the "then" is judged on the board as it stands.
        return then_add_security(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _applied| {
        then_add_security(ctx)
    }))
}

/// "Then, if they have 7 or fewer cards in their hand, they add the top card of their security stack
/// to the hand." — the hand is counted on the board AFTER the trash (§15-8-3-7). The add is a plain
/// hand-add (Q2339: NOT a §13 check, so no [Security] effect activates).
fn then_add_security(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    if ctx.game.hand_len(opp) > 7 {
        return Ok(Outcome::Nothing);
    }
    // The TOP of the security stack is the Vec tail.
    let Some(top) = ctx.game.security_len(opp).checked_sub(1) else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::MoveToHand {
        player: opp,
        zone: CardZone::Security,
        indices: vec![top],
    }]))
}

// [When Attacking]: by returning 1 opp-trash Digimon to the deck bottom, delete all opp Digimon with
// the same name as that card.
static WHEN_ATTACKING_NAMEWIPE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&RETURN_GATE),
    payment: CostPlan::One(CostPart::ReturnTrashToDeck {
        auto_all: false,
        opponent: true,
        accept: |d| d.printed_card_type() == CardType::Digimon,
        count: CostCardCount::Exact(1),
        prompt: &RETURN_PICK,
        position: CostPlacementPosition::Bottom,
    }),
    benefit: &EffectStage::Process(|ctx, input| {
        let Some(paid) = input.paid() else {
            return Ok(Outcome::Nothing);
        };
        let Some(returned_def) = paid
            .applied()
            .returned_cards(0)
            .first()
            .and_then(|id| ctx.registry.get(id))
        else {
            return Ok(Outcome::Nothing);
        };
        {
            // Targets: the opponent's battle Digimon that SHARE A NAME with the returned card —
            // the board's own same-name question, so Q2337 (exact name) and Q2338 (aliases) come
            // from one place and 完全同一名称 does not merge the two 「カリスモン」. The returned
            // card is a loose card by now, which is the half `shares_name_with_card` answers.
            Ok(ops_or_nothing(
                Simultaneous::Delete {
                    targets: ctx
                        .all_digimons(Filter::opponent_digimon())
                        .into_iter()
                        .filter(|iid| {
                            ctx.game
                                .shares_name_with_card(ctx.registry, iid, returned_def)
                        })
                        .collect(),
                }
                .into_ops(),
            ))
        }
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT13-092",
    name: "レイヴモン：バーストモード",
    card_type: CardType::Digimon,
    traits: &[crate::TypeTrait::CYBORG],
    colors: &[Color::Purple],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(15000),
    play_cost: CardNumber::new(15),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(6),
        cost: 5,
        ..DigivolveReq::EMPTY
    }],
    // [Burst Digivolve] 0 from [Ravemon] by returning 1 [Keenan Crier] to hand (+ auto EOT top-trash).
    burst: Some(BurstReq {
        return_tamer: "イクト",
        from_name: "レイヴモン",
        cost: 0,
    }),
    effect_texts: &[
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
                "[When Digivolving] Search your opponent's hand, and trash 1 card among it. Then, if they have 7 or fewer cards in their hand, they add the top card of their security stack to the hand.",
                "【進化時】相手の手札を全て確認し、その中の1枚を選んで破棄する。その後、相手の手札が7枚以下なら、相手は相手のセキュリティを上から1枚手札に加える。",
                "【進化時】確認對方全部手牌，選擇其中1張並廢除。之後，若對方手牌7張以下時，對方從對方安全區最上面將1張卡片加入手牌。",
                "【进化时】确认对方所有的手牌内容，并选择其中的1张丢弃。此后，若对方持有的手牌不多于7张，则对方将其安防区最上方的1张卡牌加入手牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] By returning 1 Digimon card from your opponent's trash to the bottom of the deck, delete all of your opponent's Digimon with the same name as that card.",
                "【アタック時】相手のトラッシュから、デジモンカード1枚をデッキの下に戻すことで、戻したカードと同じ名称の相手のデジモン全てを消滅させる。",
                "【攻擊時】從對方廢卡區中，將1張數碼寶貝卡放回卡組下面，消滅對方全數與放回的卡片同名稱的數碼寶貝。",
                "【攻击时】可从对方的废弃区中，将1张数码宝贝卡牌放回到其卡组最下方，并消灭对方所有和放回卡牌名称相同的数码宝贝。",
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
                run: |ctx| when_digivolving_search(ctx),
            },
        ),
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_ATTACKING_NAMEWIPE_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static RAVEMON: CardDef = CardDef {
        number: "T-RAVE",
        name: "レイヴモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static KEENAN: CardDef = CardDef {
        number: "T-KEENAN",
        name: "イクト",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static GREYMON: CardDef = CardDef {
        number: "T-GREY",
        name: "グレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static METALGREY: CardDef = CardDef {
        number: "T-MGREY",
        name: "メタルグレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(8),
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

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving] via burst digivolve: search + trash 1 from opp hand; opp hand ≤ 7 → adds top
    // security to hand.
    #[test]
    fn burst_digivolve_searches_and_security_add() {
        let reg = Registry::new(vec![&CARD, &RAVEMON, &KEENAN, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        // p0's Ravemon (the burst source) + Keenan Crier (the returned Tamer).
        g.players[0].battle.push(inst(1, &["T-RAVE"]));
        g.players[0].battle.push(inst(2, &["T-KEENAN"]));
        g.players[0].hand = vec!["BT13-092".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3]; // §8-3-3 draw
        g.players[1].hand = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[1].security = vec![
            SecCard::down("T-FILL".into()),
            SecCard::down("T-GREY".into()),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::BurstDigivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
            tamer: 2,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // opp hand: started 2, lost 1 to trash, gained the top security card (T-GREY) → 2 total.
        assert!(
            c.players[1].trash.iter().any(|x| x == "T-FILL"),
            "a card was trashed from opp hand"
        );
        assert!(
            c.players[1].hand.iter().any(|x| x == "T-GREY"),
            "opp added their top security card"
        );
        assert_eq!(c.players[1].security.len(), 1, "opp security shrank by 1");
    }

    // The "7 or fewer cards in their hand" test is taken on the board AFTER the trash —
    // an opponent holding exactly 8 is at 7 when the "then" resolves, so the security add fires.
    // (A pre-op read would see 8 and skip it.)
    #[test]
    fn hand_size_is_counted_after_the_trash() {
        let reg = Registry::new(vec![&CARD, &RAVEMON, &KEENAN, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-RAVE"]));
        g.players[0].battle.push(inst(2, &["T-KEENAN"]));
        g.players[0].hand = vec!["BT13-092".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].hand = vec!["T-FILL".into(); 8]; // exactly 8 → 7 after the trash
        g.players[1].security = vec![
            SecCard::down("T-FILL".into()),
            SecCard::down("T-GREY".into()),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::BurstDigivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
            tamer: 2,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1].hand.iter().any(|x| x == "T-GREY"),
            "the post-trash hand is 7, so the opponent added their top security card"
        );
        assert_eq!(c.players[1].security.len(), 1);
    }

    // 完全同一名称 ②: the two 「カリスモン」 are DIFFERENT names — one carries [Appmon], the other
    // does not — so returning the [Appmon] one does not wipe the other. Revert the filter to the
    // raw `effective_names` + `ctx.name_is` string match → the non-[Appmon] one is deleted too.
    #[test]
    fn the_namewipe_does_not_cross_families() {
        fn survives(returned: &'static CardDef) -> bool {
            let reg = Registry::new(vec![
                &CARD,
                &crate::cards::card_ex8_045::CARD, // カリスモン, no [Appmon] — on the field
                returned,
                &FILLER,
            ]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 4;
            g.memory = 5;
            g.next_iid = 50;
            g.players[0].battle.push(inst(1, &["BT13-092"]));
            g.players[1].battle.push(inst(20, &["EX8-045"]));
            g.players[1].trash = vec![(returned.number.to_string()).into()];
            g.players[1].security = vec![SecCard::down("T-FILL".into())];
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            });
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 20 {
                guard += 1;
                let kind = e.decision().expect("d").kind.selection_kind().clone();
                r = match kind {
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        e.answer_choice(Answer::Bool(true))
                    }
                    DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Bool(false)),
                };
            }
            e.committed().players[1].battle.iter().any(|i| i.iid == 20)
        }
        assert!(
            survives(&crate::cards::card_bt21_073::CARD),
            "the [Appmon] カリスモン names a different card — the field one survives"
        );
        assert!(
            !survives(&crate::cards::card_bt25_058::CARD),
            "the other non-[Appmon] カリスモン IS the same name — the field one is wiped"
        );
    }

    // [When Attacking]: return opp-trash [Greymon] → delete all opp [Greymon] (not MetalGreymon, Q2337).
    #[test]
    fn attacking_returns_trash_and_namewipes() {
        let reg = Registry::new(vec![&CARD, &GREYMON, &METALGREY, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT13-092"])); // the attacker
        g.players[1].battle.push(inst(20, &["T-GREY"])); // deleted (same name)
        g.players[1].battle.push(inst(21, &["T-MGREY"])); // survives (different name)
        g.players[1].trash = vec!["T-GREY".into()];
        g.players[1].security = vec![SecCard::down("T-FILL".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "opp Greymon deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 21),
            "opp MetalGreymon survived (Q2337)"
        );
        assert!(
            c.players[1].deck.iter().any(|x| x == "T-GREY"),
            "the returned Greymon went to the deck"
        );
    }
}
