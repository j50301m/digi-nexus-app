//! BT12-098 Watchmaker（時計屋のおやじ） — Tamer / White / play 3
//! Traits: (none)
//! [Effect]
//!   [On Play] Reveal the top 3 cards of your deck. Add 1 Digimon card with ＜Save＞ in its text and
//!     1 card with the [Hunter] trait among them to your hand. Place the rest at the bottom of your
//!     deck in any order.
//!   [Main] If you have 4 or more Tamers in play, by suspending this Tamer, 1 of your Digimon with
//!     ＜Save＞ in its text gains ＜Security Attack +1＞ for the turn.
//!   [Security] Play this card without paying the cost.
//! [Inherited] (none)
//!
//! References: Q2231, Q2232, §4-23.

use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt12_098::GROUP_SAVE_DIGIMON;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt12_098::GROUP_HUNTER_CARD;

use crate::decision::prompt::catalog::bt12_098::REVEAL_HUNTER_PICK;
use crate::decision::prompt::catalog::bt12_098::REVEAL_SAVE_PICK;
use crate::decision::prompt::catalog::bt12_098::SECA_GATE;
use crate::decision::prompt::catalog::bt12_098::SECA_PICK;

fn on_play_reveal(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            let offsets_where = |pred: &dyn Fn(&RevealedCard) -> bool| -> Vec<DeckOffset> {
                revealed_offsets_where(&reveal, pred)
            };
            // ONE window: "add 1 ＜Save＞-text Digimon and 1 [Hunter]-trait card" (each mandatory
            // when present, Q2232) — "a card taken as the ＜Save＞-Digimon can't also be the [Hunter] one"
            // is the window's unconditional cross-role exclusion.
            let save_offsets = offsets_where(&|d| {
                d.card_type() == CardType::Digimon
                    && crate::card_query::catalog::bt12_098::SAVE_TEXT.matches(&d)
            });
            let hunter_offsets =
                offsets_where(&|d| crate::card_query::catalog::bt12_098::TRAIT_EXACT_1.matches(&d));
            let sets = ctx.pick_roles_from_revealed_prompt(
                &reveal,
                vec![
                    RevealRoleSpec {
                        label: REVEAL_SAVE_PICK.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_SAVE_DIGIMON.clone()),
                            eligible: save_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: REVEAL_HUNTER_PICK.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_HUNTER_CARD.clone()),
                            eligible: hunter_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                ],
                &REVEAL_ROLES_WINDOW,
            )?;
            let mut to_hand_offsets: Vec<DeckOffset> = sets.first().cloned().unwrap_or_default();
            to_hand_offsets.extend(sets.get(1).cloned().unwrap_or_default());
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

/// "4 or more Tamers in play" — the controller's battle-area Tamer tops (face-up).
fn your_tamer_count(ctx: &Ctx) -> usize {
    ctx.game
        .battle(ctx.controller)
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer()))
        .count()
}

/// `[Main]` legality (§15-8-4-4-1): the printed "4 or more Tamers in play" condition AND the suspend
/// cost being payable. Owning a ＜Save＞ Digimon to grant to is NOT part of it (§15-7-5).
fn can_seca(ctx: &Ctx) -> bool {
    let Some(me) = ctx.self_iid.clone() else {
        return false;
    };
    your_tamer_count(ctx) >= 4
        && !common::is_suspended(ctx.game, &me)
        && !ctx.restricted(&me, Restriction::Suspend)
}

const MAIN_GRANT_SECA_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        if your_tamer_count(ctx) < 4 {
            return false;
        }
        // §15-7-2: the suspend cost must be payable. §15-7-5: owning no ＜Save＞ Digimon just leaves the
        // grant half with nothing to do, so it is not a reason to withhold the gate.
        if common::is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) {
            return false;
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SECA_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            // §15-8-3-7: the candidates are read after the cost was paid.
            let targets = ctx.all_digimons(
                Filter::your_digimon().in_text(&crate::card_query::catalog::bt12_098::SAVE_TEXT),
            );
            let Some(target) = ctx
                .pick_from_iids_prompt(targets, 1, 1, &SECA_PICK)?
                .first()
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::GrantKeyword {
                targets: vec![target],
                keyword: Kw::SecurityAttack(1),
                duration: Duration::ThisTurn,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT12-098",
    name: "時計屋のおやじ",
    card_type: CardType::Tamer,
    colors: &[Color::White],
    play_cost: CardNumber::new(3),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying the cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Reveal the top 3 cards of your deck. Add 1 Digimon card with ＜Save＞ in its text and 1 card with the [Hunter] trait among them to your hand. Place the rest at the bottom of your deck in any order.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の≪セーブ≫の記述があるデジモンカードと特徴に「ハンター」を持つカード1枚ずつを手札に加える。残りは好きな順番でデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中有記載《儲存》的數碼寶貝卡和擁有「狩獵者」特徵的卡片各1張加入手牌。其餘卡片依任意順序放回卡組下面。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张记述有《保存》的数码宝贝卡牌和1张拥有“猎人”特征的卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] If you have 4 or more Tamers in play, by suspending this Tamer, 1 of your Digimon with ＜Save＞ in its text gains ＜Security Attack +1＞ for the turn.",
                "【メイン】自分のテイマーが4体以上いるとき、このテイマーをレストさせることで、このターンの間、≪セーブ≫の記述がある自分のデジモン1体は≪セキュリティアタック+1≫を得る。",
                "【主要】場上存在我方馴獸師4隻以上時，使此馴獸師休息，在這個回合，我方1隻有記載《儲存》的數碼寶貝獲得《安全區攻擊+1》。",
                "【主要】当我方的场上存在4张或更多驯兽师时，可将此驯兽师转换为休息状态，本回合中，我方1只记述有《保存》的数码宝贝获得《安防攻击+1》效果。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_reveal(ctx),
            },
        ),
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtActivation(can_seca)),
                stages: &MAIN_GRANT_SECA_STAGES,
            },
        ),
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
    ],
    prints_save: true,
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SAVE_DIGIMON: CardDef = CardDef {
        number: "T-SAVE",
        name: "Savemon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        prints_save: true,
        ..CardDef::EMPTY
    };
    static HUNTER_CARD: CardDef = CardDef {
        number: "T-HUNT",
        name: "Huntmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::HUNTER],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Sometamer",
        card_type: CardType::Tamer,
        colors: &[Color::White],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: reveal 3 → add a ＜Save＞ Digimon + a [Hunter] card; the rest go to the deck bottom.
    #[test]
    fn on_play_adds_save_and_hunter() {
        let reg = Registry::new(vec![&CARD, &SAVE_DIGIMON, &HUNTER_CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, &["BT12-098"]));
        // Deck top→down: T-SAVE, T-HUNT, T-PLN (offset 0 = top = last element).
        g.players[0].deck = vec!["T-PLN".into(), "T-HUNT".into(), "T-SAVE".into()];
        // Trigger [On Play] via a real play from hand.
        g.players[0].hand = vec!["BT12-098".into()];
        // Remove the pre-placed instance — play it from hand instead so [On Play] fires.
        g.players[0].battle.clear();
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
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                // ONE window: the ＜Save＞ Digimon role and the [Hunter] card role, each greedily
                // taking its first eligible option.
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    e.answer_choice(greedy_role_answer(&roles))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-SAVE"),
            "added the ＜Save＞ Digimon"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-HUNT"),
            "added the [Hunter] card"
        );
        // The remaining card went to the deck bottom (front of the Vec).
        assert_eq!(
            c.players[0].deck.first().map(|card| card.as_str()),
            Some("T-PLN"),
            "the rest to deck bottom"
        );
    }

    // [Main]: with ≥4 Tamers, suspend self → a ＜Save＞ Digimon gains ＜Security Attack +1＞.
    #[test]
    fn main_grants_security_attack_with_four_tamers() {
        let reg = Registry::new(vec![&CARD, &SAVE_DIGIMON, &TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, &["BT12-098"])); // Watchmaker (a Tamer, #1)
        g.players[0].battle.push(on_field(2, &["T-TAM"]));
        g.players[0].battle.push(on_field(3, &["T-TAM"]));
        g.players[0].battle.push(on_field(4, &["T-TAM"])); // 4 Tamers total
        g.players[0].battle.push(on_field(5, &["T-SAVE"])); // a ＜Save＞ Digimon target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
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
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![5])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 5, Property::SecurityAttack(1)),
            "the ＜Save＞ Digimon gained ＜Security Attack +1＞"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "Watchmaker suspended as the cost"
        );
    }

    // [Main] not offered with fewer than 4 Tamers.
    #[test]
    fn main_not_offered_below_four_tamers() {
        use crate::legal_actions;
        let reg = Registry::new(vec![&CARD, &SAVE_DIGIMON, &TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, &["BT12-098"]));
        g.players[0].battle.push(on_field(2, &["T-TAM"]));
        g.players[0].battle.push(on_field(3, &["T-TAM"])); // only 3 Tamers
        g.players[0].battle.push(on_field(5, &["T-SAVE"]));
        assert!(
            !legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 }),
            "with only 3 Tamers the [Main] is NOT offered"
        );
    }

    // §15-7-5 (ruling 99): with the printed "4 or more Tamers" condition met and the suspend
    // payable, the [Main] stays legal and the gate is asked even with no ＜Save＞ Digimon to grant
    // to. The Tamer really suspends, nothing is granted, and no §15-7-2 line is emitted.
    #[test]
    fn the_suspend_gate_is_offered_with_no_save_digimon_to_grant_to() {
        use crate::legal_actions;
        let reg = Registry::new(vec![&CARD, &PLAIN, &TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, &["BT12-098"])); // Watchmaker (a Tamer, #1)
        g.players[0].battle.push(on_field(2, &["T-TAM"]));
        g.players[0].battle.push(on_field(3, &["T-TAM"]));
        g.players[0].battle.push(on_field(4, &["T-TAM"])); // 4 Tamers total
        g.players[0].battle.push(on_field(5, &["T-PLN"])); // no ＜Save＞ Digimon anywhere
        assert!(
            legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 }),
            "the [Main] is legal: the printed condition holds and the suspend is payable"
        );
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision,
            "the gate is asked"
        );
        let d = e.decision().expect("the gate");
        assert!(matches!(d.kind, DecisionKind::Optional { .. }));
        assert_eq!(d.prompt.intent, PickIntent::MayActivate);
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::Idle,
            "the grant half asks nothing — no ＜Save＞ Digimon"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the cost really was paid"
        );
        assert!(
            !crate::has_keyword(c, &reg, 5, Property::SecurityAttack(1)),
            "the non-＜Save＞ Digimon was never a candidate"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }

    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 100;
        g.players[1].battle.push(on_field(1, &["T-PLN"]));
        g.players[0].security = vec!["BT12-098".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT12-098")),
            "the Tamer played from security for free"
        );
    }
}
