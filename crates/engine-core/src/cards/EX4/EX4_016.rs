//! EX4-016 Greymon（グレイモン） — Digimon / Blue / Lv.4 / DP 4000 / play 4 / Champion / Virus / [Dinosaur]/[Blue Flare].
//! Digivolve: Blue/Black Lv.3: Cost 3 (§4-24 dual-colour = two single-colour OR lines).
//! [Effect]
//!   [On Play] Reveal the top 3 cards of your deck. Add 1 [Kiriha Aonuma] and 1 blue or black card
//!     with DigiXros requirements among them to your hand. Trash the rest.
//!   [On Deletion] ＜Save＞ (You may place this card under one of your Tamers.)
//! [Inherited]
//!   [When Attacking] ＜Draw 1＞. (Draw 1 card from your deck.)
//! [Security] (none)
//!
//! References: Q3457, Q3458.

use crate::card_query::catalog::ex4_016 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex4_016::GROUP_KIRIHA_AONUMA;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex4_016::GROUP_BLUE_BLACK_XROS;

use crate::decision::prompt::catalog::ex4_016::KIRIHA_PICK;
use crate::decision::prompt::catalog::ex4_016::XROS_PICK;

/// A blue OR black card with DigiXros requirements (`!digixros.is_empty()`).
fn blue_or_black_xros(d: &impl CardFacts) -> bool {
    d.has_digixros() && (d.has_color(Color::Blue) || d.has_color(Color::Black))
}

fn on_play_reveal(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::Trash,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            let offsets_where = |pred: &dyn Fn(&RevealedCard) -> bool| -> Vec<DeckOffset> {
                revealed_offsets_where(&reveal, pred)
            };
            // ONE window: the [Kiriha Aonuma] add and the blue/black DigiXros add are roles
            // over the same reveal, each mandatory when present (Q3458) — "two distinct cards" is the
            // window's unconditional cross-role exclusion.
            let kiriha_offsets = offsets_where(&|d| d.matches_name(&query::NAME_EXACT_1));
            let xros_offsets = offsets_where(&|d| blue_or_black_xros(d));
            let sets = ctx.pick_roles_from_revealed_prompt(
                &reveal,
                vec![
                    RevealRoleSpec {
                        label: KIRIHA_PICK.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_KIRIHA_AONUMA.clone()),
                            eligible: kiriha_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: XROS_PICK.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_BLUE_BLACK_XROS.clone()),
                            eligible: xros_offsets,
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
                rest: RevealRemainder::Trash,
            }]))
        },
    ))
}

fn inherited_when_attacking_draw(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX4-016",
    name: "グレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    prints_save: true,
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DINOSAUR, crate::TypeTrait::BLUE_FLARE],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] ＜Save＞ (You may place this card under one of your Tamers.)",
                "【消滅時】≪セーブ≫（このカードを自分のテイマーの下に置ける）",
                "【消滅時】《儲存》（可將這張卡片放置在我方馴獸師下面）",
                "【消灭时】《保存》（可以将此卡牌置于我方驯兽师的下方）",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] ＜Draw 1＞. (Draw 1 card from your deck.)",
                "【アタック時】≪1ドロー≫（自分のデッキからカードを1枚引く）。",
                "【攻擊時】《1抽》（從我方的卡組中抽取1張卡片）。",
                "【攻击时】《抽1张卡》（从我方的卡组上方抽取1张卡牌）",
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
                "[On Play] Reveal the top 3 cards of your deck. Add 1 [Kiriha Aonuma] and 1 blue or black card with DigiXros requirements among them to your hand. Trash the rest.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の「蒼沼キリハ」と青か黒のデジクロス条件を持つカード1枚ずつを手札に加える。残りは破棄する。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中的「蒼沼桐葉」和持有數碼合體條件的藍色或黑色卡片各1張加入手牌。廢除其餘卡片。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张“苍沼切羽”和1张蓝色或黑色且拥有数码合体条件的卡牌加入手牌。剩余的卡牌丢弃。",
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
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| save_on_deletion(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_when_attacking_draw(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static KIRIHA: CardDef = CardDef {
        number: "T-KIR",
        name: "蒼沼キリハ",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static XROS: CardDef = CardDef {
        number: "T-XROS",
        name: "Xrosmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        digixros: &[XrosReq {
            materials: &[XrosMaterialSpec {
                ..XrosMaterialSpec::EMPTY
            }],
            cost_reduction: 0,
            distinct_numbers: false,
            distinct_names: false,
        }],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // A Tamer whose [Main] deletes instance 1 — the ＜Save＞ trigger.
    static KILLER: CardDef = CardDef {
        number: "T-KILL",
        name: "Killermon",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    // [On Deletion] ＜Save＞ (effect index 1): the deleted Greymon goes under your Tamer.
    #[test]
    fn on_deletion_save_places_self_under_tamer() {
        let reg = Registry::new(vec![&CARD, &KIRIHA, &XROS, &FILLER, &KILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX4-016"]));
        g.players[0].battle.push(inst(2, &["T-KIR"]));
        g.players[0].battle.push(inst(3, &["T-KILL"])); // also a Tamer → the destination is a pick
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::ActivateMain { iid: 3 },
            &[Answer::Optional(Some(Box::new(Answer::Iids(vec![2]))))],
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Greymon was deleted"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .map(|i| i.stack()),
            Some(vec!["EX4-016".to_string(), "T-KIR".to_string()]),
            "＜Save＞ placed it under the Tamer"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "EX4-016"),
            "…so it left the trash"
        );
    }

    // Inherited [When Attacking] (effect index 2): the carrier attacking draws you 1.
    #[test]
    fn inherited_when_attacking_draws_one() {
        let reg = Registry::new(vec![&CARD, &KIRIHA, &XROS, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX4-016", "T-XROS"])); // the carrier wearing the box
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].security = vec![SecCard::down("T-FILL".into())];
        g.players[1].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].hand,
            vec!["T-FILL".to_string()],
            "the inherited box drew 1 on the attack declaration"
        );
        assert_eq!(c.players[0].deck.len(), 2, "…off the deck");
    }

    #[test]
    fn on_play_adds_both_targets_and_trashes_rest() {
        let reg = Registry::new(vec![&CARD, &KIRIHA, &XROS, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 50;
        g.memory = 8;
        g.players[0].hand = vec!["EX4-016".into()];
        // Deck top (offset 0..2): Kiriha, Xros, Filler.  Vec top = last element.
        g.players[0].deck = vec!["T-FILL".into(), "T-XROS".into(), "T-KIR".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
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
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    e.answer_choice(greedy_role_answer(&roles))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-KIR"),
            "added Kiriha Aonuma"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-XROS"),
            "added the DigiXros card"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-FILL"),
            "trashed the rest"
        );
    }
}
