//! EX7-052 Tsukaimon（ツカイモン） — Purple Digimon, Lv.3, DP 1000, play cost 3, Rookie, Virus, [Mammal].
//! Digivolve: Purple Lv.2: Cost 0.
//! [Effect]
//!   [On Play] Reveal the top 3 cards of your deck. Among them, add 1 card with [Lilithmon] in its
//!     text to the hand and trash 1 purple card. Return the rest to the bottom of the deck.
//! [Inherited]
//!   [Opponent's Turn] [Once Per Turn] When any of your opponent's Digimon attack, by deleting 1 of
//!     your other Digimon, end that attack.
//! [Security] (none)
//! Q&A:
//!   Q3858 — the inherited "by deleting 1 of your OTHER Digimon" is a §15-7 cost: if you CAN'T delete
//!           one, the attack is NOT ended.
//!   Q3859 — "end that attack" transitions straight to end-of-attack timing (no counter/block).
//!   Q3860 — it ends even an effect-immune attacker's attack.

use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex7_052::GROUP_LILITHMON_TEXT;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex7_052::GROUP_PURPLE_TRASH;

use crate::decision::prompt::catalog::ex7_052::ADD_LILITHMON;
use crate::decision::prompt::catalog::ex7_052::END_COST_PICK;
use crate::decision::prompt::catalog::ex7_052::END_GATE;
use crate::decision::prompt::catalog::ex7_052::TRASH_PURPLE;

/// A card with [Lilithmon] in its text (name / traits / effect text — the §A7 text family).
fn lilithmon_in_text(r: &RevealedCard) -> bool {
    crate::card_query::catalog::ex7_052::TEXT_LILITHMON.matches(r)
}

/// A purple card (a deck card has no board modifiers → read the printed colours).
fn is_purple(r: &RevealedCard) -> bool {
    r.has_color(Color::Purple)
}

/// `[On Play]`: reveal top 3, add 1 [Lilithmon]-in-text card to hand + trash 1 purple card (disjoint),
/// return the rest to the deck bottom.
fn on_play(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let revealed = ctx.revealed(&batch);
            if revealed.is_empty() {
                return Ok(Outcome::Nothing);
            }
            // ONE window: the [Lilithmon]-text add (→ hand) and the purple trash (→ trash)
            // are roles over the same reveal — "one physical card counted once" is the window's
            // unconditional cross-role exclusion.
            let add_eligible = revealed_offsets_where(&revealed, lilithmon_in_text);
            let trash_eligible = revealed_offsets_where(&revealed, is_purple);
            let sets = ctx.pick_roles_from_revealed_prompt(
                &revealed,
                vec![
                    RevealRoleSpec {
                        label: ADD_LILITHMON.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_LILITHMON_TEXT.clone()),
                            eligible: add_eligible,
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: TRASH_PURPLE.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_PURPLE_TRASH.clone()),
                            eligible: trash_eligible,
                            min: 1,
                            max: 1,
                        }],
                    },
                ],
                &REVEAL_ROLES_WINDOW,
            )?;
            let add_offset: Option<DeckOffset> = sets.first().and_then(|s| s.first().copied());
            let trash_offset: Option<DeckOffset> = sets.get(1).and_then(|s| s.first().copied());
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![
                    RevealRoute::Trash(trash_offset.into_iter().collect()),
                    RevealRoute::Hand(add_offset.into_iter().collect()),
                ],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

/// Inherited `[Opponent's Turn][Once Per Turn]`: when an opponent's Digimon attacks, by deleting 1 of
/// your OTHER Digimon, end the attack (Q3858 — no payable cost ⇒ the attack is not ended).
const INHERITED_END_ATTACK_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&END_GATE),
    payment: CostPlan::One(CostPart::DeleteField {
        may_decline: false,
        read: None,
        candidates: |ctx| {
            let Some(me) = ctx.self_iid.clone() else {
                return Vec::new();
            };
            let cost_cands = ctx.all_digimons(Filter::your_digimon().exclude(Some(me)));
            if cost_cands.is_empty() {
                return Vec::new();
            }
            cost_cands
        },
        prompt: &END_COST_PICK,
    }),
    benefit: &EffectStage::Process(|_ctx, _| Ok(Outcome::Sequence(vec![Op::EndTheAttack]))),
});

pub static CARD: CardDef = CardDef {
    number: "EX7-052",
    name: "ツカイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MAMMAL],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Opponent's Turn] [Once Per Turn]",
                "【相手のターン】[ターンに1回]",
                "【對方回合】［每回合1次］",
                "【对方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Opponent's Turn] [Once Per Turn] When any of your opponent's Digimon attack, by deleting 1 of your other Digimon, end that attack.",
                "【相手のターン】[ターンに1回]相手のデジモンがアタックしたとき、他の自分のデジモン1体を消滅させることで、そのアタックを終了する。",
                "【對方回合】［每回合1次］對方的數碼寶貝攻擊時，消滅我方1隻其他的數碼寶貝，使該攻擊結束。",
                "【对方的回合】[每回合1次]当对方的数码宝贝进行攻击时，可消灭我方另1只数码宝贝，并结束该次攻击。",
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
                "[On Play] Reveal the top 3 cards of your deck. Among them, add 1 card with [Lilithmon] in its text to the hand and trash 1 purple card. Return the rest to the bottom of the deck.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の「リリスモン」の記述があるカード1枚を手札に加え、紫のカード1枚を破棄する。残りはデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中1張有記載「莉莉絲獸」的卡片加入手牌、廢除1張紫色卡片。其餘卡片放回卡組下面。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张记述有“莉莉丝兽”的卡牌加入手牌，丢弃其中1张紫色卡牌。剩余的卡牌放回到卡组最下方。",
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
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::staged(
            When::WhenOpponentAttacks,
            StagedEffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                stages: &INHERITED_END_ATTACK_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Lilithmon]-in-text card without the name — via a whitelisted number (EX6-070 Phantom Pain).
    static LILI_TEXT: CardDef = CardDef {
        number: "EX6-070",
        name: "PhantomPain",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A plain purple card (the trash target).
    static PURPLE: CardDef = CardDef {
        number: "T-PUR",
        name: "Purplemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A red card (never a purple-trash target, never [Lilithmon]-text).
    static RED: CardDef = CardDef {
        number: "T-RED",
        name: "Redmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An opponent attacker and a Lv.4 top for the inherited box.
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OTHER: CardDef = CardDef {
        number: "T-OTH",
        name: "Othermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 60;
        g
    }

    // REVERT-PROOF: reveal 3 (Lilithmon-text, purple, red). Add the Lilithmon-text card to hand
    // (offset 0) AND trash the purple card (offset 1); the red returns to the deck bottom.
    #[test]
    fn on_play_adds_lilithmon_text_and_trashes_purple() {
        let reg = Registry::new(vec![&CARD, &LILI_TEXT, &PURPLE, &RED]);
        let mut g = base_game();
        // Deck top→down: LILI_TEXT (offset0=very top), PURPLE (offset1), RED (offset2).
        g.players[0].deck = vec!["T-RED".into(), "T-PUR".into(), "EX6-070".into()];
        // ONE window: RoleIndices address the WHOLE reveal in list order — the add role takes
        // position 0 (LILI_TEXT) and the trash role takes position 1 (PURPLE).
        let answers = [Answer::RoleIndices(vec![vec![0], vec![1]])];
        let top: Vec<_> = g.players[0]
            .deck
            .iter()
            .rev()
            .map(|c| c.number().clone())
            .collect();
        let game = play_reveal_fixture(g, &reg, CARD.number, answers.to_vec());
        let hand = &game.players[0]
            .hand
            .iter()
            .map(|c| c.number().clone())
            .collect::<Vec<_>>();
        let trash = &game.players[0]
            .trash
            .iter()
            .map(|c| c.number().clone())
            .collect::<Vec<_>>();
        assert!(
            hand == &vec![top[0].clone()] && trash == &vec![top[1].clone()],
            "hand={hand:?}, trash={trash:?}"
        );
    }

    // Box coverage: the same `[On Play]` (effect[0]) driven through `Engine` — both
    // siblings build a `Ctx` by hand, so the box never executed inside a run.
    #[test]
    fn on_play_through_engine_adds_and_trashes() {
        let reg = Registry::new(vec![&CARD, &LILI_TEXT, &PURPLE, &RED]);
        let mut g = base_game();
        g.memory = 6; // play cost 3 → 3 left, so the turn does not pass mid-effect
        g.players[0].hand = vec!["EX7-052".into()];
        // Deck bottom→top: RED (offset 2), PURPLE (offset 1), LILI_TEXT (offset 0 = the very top).
        g.players[0].deck = vec!["T-RED".into(), "T-PUR".into(), "EX6-070".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::RoleIndices(vec![vec![0], vec![1]])],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].hand,
            vec!["EX6-070".to_string()],
            "the [Lilithmon]-text card was added to hand"
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-PUR".to_string()),
            "the purple card was trashed"
        );
        assert_eq!(
            c.players[0].deck,
            vec!["T-RED".to_string()],
            "the rest went to the bottom of the deck"
        );
    }

    // No purple card among the revealed → nothing is trashed (only the add happens).
    #[test]
    fn no_purple_means_no_trash() {
        let reg = Registry::new(vec![&CARD, &LILI_TEXT, &RED]);
        let mut g = base_game();
        g.players[0].deck = vec!["T-RED".into(), "T-RED".into(), "EX6-070".into()];
        // ONE window: the purple role's only eligible (the purple LILI_TEXT) is taken by the add
        // role, so the drained trash role answers the empty set.
        let answers = [Answer::RoleIndices(vec![vec![0], vec![]])];
        let top: Vec<_> = g.players[0]
            .deck
            .iter()
            .rev()
            .map(|c| c.number().clone())
            .collect();
        let game = play_reveal_fixture(g, &reg, CARD.number, answers.to_vec());
        let hand = &game.players[0]
            .hand
            .iter()
            .map(|c| c.number().clone())
            .collect::<Vec<_>>();
        let trash = &game.players[0]
            .trash
            .iter()
            .map(|c| c.number().clone())
            .collect::<Vec<_>>();
        assert!(
            hand == &vec![top[0].clone()] && trash.is_empty(),
            "hand={hand:?}, trash={trash:?}"
        );
    }

    // Inherited [Opponent's Turn]: by deleting 1 of your OTHER Digimon, end the opponent's attack.
    // A ＜Evade＞ Digimon: its owner may suspend it instead of letting it be deleted (§16-22).
    static EVADER: CardDef = CardDef {
        number: "T-EVA",
        name: "Evademon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        properties: &[Property::Evade],
        ..CardDef::EMPTY
    };

    // §15-7-2 (Q4775): the sacrifice evades ⇒ the "by deleting 1 of your other Digimon"
    // cost was not executed ⇒ the attack is NOT ended and the security check happens as usual.
    #[test]
    fn an_evaded_sacrifice_does_not_end_the_attack() {
        let reg = Registry::new(vec![&CARD, &TOP, &EVADER, &OPP, &FILL]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — p1 attacks
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX7-052", "T-TOP"]));
        g.players[0].battle.push(inst(2, &["T-EVA"]));
        g.players[0].security = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                // The activation gate, then the ＜Evade＞ offer — both yes.
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(guard < 20, "decision loop did not settle");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 2 && i.suspended),
            "the sacrifice evaded (suspended, still on the field)"
        );
        assert_eq!(
            c.players[0].security.len(),
            1,
            "§15-7-2: the cost was not executed ⇒ the attack was NOT ended (one security checked)"
        );
    }

    #[test]
    fn inherited_ends_attack_by_deleting_other() {
        let reg = Registry::new(vec![&CARD, &TOP, &OTHER, &OPP, &FILL]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — p1 attacks
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX7-052", "T-TOP"])); // Tsukaimon buried under a Lv.4 top
        g.players[0].battle.push(inst(2, &["T-OTH"])); // the OTHER Digimon to delete (cost)
        g.players[0].security = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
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
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(
                        options,
                        vec![2],
                        "only the OTHER friendly Digimon is a cost target"
                    );
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the other Digimon deleted (cost)"
        );
        assert_eq!(
            c.players[0].security.len(),
            2,
            "the attack was ended before the security check"
        );
    }
}
