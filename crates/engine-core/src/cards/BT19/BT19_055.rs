//! BT19-055 Monitamon（モニタモン） — Black Digimon / Lv.3 / DP 1000 / play cost 3 / Rookie / Data /
//!   [CRT]/[Twilight]/[Xros Heart].
//! Digivolve: Black Lv.2: Cost 0.
//! Effect: [On Deletion] Reveal the top 3 cards of your deck. Among them, add 1 card with
//!           [Knightmon] in its text or the [Twilight] trait to the hand and place 1 such card
//!           under your Tamers. Return the rest to the bottom of the deck.
//! Inherited: ＜Reboot＞ (This Digimon also unsuspends in your opponent's unsuspend phase.)
//! Security: (none)
//! Q&A:
//!   Q3113: "add as many as possible" — both the add-to-hand AND the place-under are mandatory up
//!          to availability (you must do each when an eligible card exists).
//!   Q3114: if you reveal only 1 applicable card, you can't place it under a Tamer — you ADD it to
//!          your hand (the hand-add takes priority; the place-under needs a SECOND applicable card).
//!
//! Q&A references: Q6051.

use crate::card_query::catalog::bt19_055 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt19_055::GROUP_KNIGHTMON_TWILIGHT_ADD;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt19_055::GROUP_KNIGHTMON_TWILIGHT_UNDER;

use crate::decision::prompt::catalog::bt19_055::ADD_HAND;
use crate::decision::prompt::catalog::bt19_055::PLACE_UNDER;
use crate::decision::prompt::catalog::bt19_055::TAMER_PICK;

/// "1 card with [Knightmon] in its text or the [Twilight] trait" — the reveal/place predicate.
fn knightmon_text_or_twilight(r: &RevealedCard) -> bool {
    crate::card_query::catalog::bt19_055::TEXT_KNIGHTMON.matches(r)
        || r.matches_trait(&query::TRAIT_EXACT_TWILIGHT)
}

fn on_deletion(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let revealed = ctx.revealed(&batch);
            // ONE window: the hand add (mandatory, Q3113/Q3114) and the place-under-Tamer are
            // roles over the same eligible cards — "1 DISTINCT eligible card" is the window's unconditional
            // cross-role exclusion (Q3114: a lone match drains the place role and just goes to hand). The
            // place role exists only while a Tamer is in play; the TAMER pick stays a separate question.
            let eligible = revealed_offsets_where(&revealed, knightmon_text_or_twilight);
            let tamers: Vec<Iid> = ctx
                .game
                .battle(p)
                .filter(|i| {
                    top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer())
                })
                .map(|i| i.iid())
                .collect();
            let mut roles = vec![RevealRoleSpec {
                label: ADD_HAND.clone(),
                groups: vec![RevealGroup {
                    label: GroupLabel::Text(GROUP_KNIGHTMON_TWILIGHT_ADD.clone()),
                    eligible: eligible.clone(),
                    min: 1,
                    max: 1,
                }],
            }];
            if !tamers.is_empty() {
                roles.push(RevealRoleSpec {
                    label: PLACE_UNDER.clone(),
                    groups: vec![RevealGroup {
                        label: GroupLabel::Text(GROUP_KNIGHTMON_TWILIGHT_UNDER.clone()),
                        eligible,
                        min: 1,
                        max: 1,
                    }],
                });
            }
            let sets =
                ctx.pick_roles_from_revealed_prompt(&revealed, roles, &REVEAL_ROLES_WINDOW)?;
            let hand_offsets: Vec<DeckOffset> = sets.first().cloned().unwrap_or_default();
            let mut to_under_tamer_faceup: Option<(Iid, Vec<DeckOffset>)> = None;
            if let Some(&under_offset) = sets.get(1).and_then(|s| s.first()) {
                let tamer = match tamers.as_slice() {
                    [only] => Some(only.clone()),
                    _ => ctx
                        .with_revealed(
                            &revealed,
                            ctx.pick_from_iids_prompt(tamers, 1, 1, &TAMER_PICK),
                        )?
                        .into_iter()
                        .next(),
                };
                let Some(tamer) = tamer else {
                    return Ok(Outcome::Nothing);
                };
                to_under_tamer_faceup = Some((tamer, vec![under_offset]));
            }
            Ok(Outcome::Sequence(vec![{
                let mut routes = vec![RevealRoute::Hand(hand_offsets)];
                if let Some((host, offsets)) = to_under_tamer_faceup {
                    routes.push(RevealRoute::Under {
                        host,
                        offsets,
                        face_down: false,
                        tamer_only: true,
                    });
                }
                Op::RouteRevealed {
                    batch,
                    routes,
                    rest: RevealRemainder::DeckBottom,
                }
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT19-055",
    name: "モニタモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[
        crate::TypeTrait::CRT,
        crate::TypeTrait::TWILIGHT,
        crate::TypeTrait::XROS_HEART,
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Deletion]",
            "【消滅時】",
            "【消滅時】",
            "【消灭时】",
        )),
        text: PromptText::new(
            "[On Deletion] Reveal the top 3 cards of your deck. Among them, add 1 card with [Knightmon] in its text or the [Twilight] trait to the hand and place 1 such card under your Tamers. Return the rest to the bottom of the deck.",
            "【消滅時】自分のデッキの上から3枚オープンする。その中の「ナイトモン」の記述があるか特徴に「トワイライト」を持つカード1枚を手札に加え、1枚を自分のテイマーの下に置く。残りはデッキの下に戻す。",
            "【消滅時】從我方卡組最上面翻開3張卡片。將其中有記載「騎士獸」的卡片或擁有「Twilight」特徵的卡片1張加入手牌、1張放置在我方馴獸師下面。其餘卡片放回卡組下面。",
            "【消灭时】翻开我方卡组最上方的3张卡牌。将其中1张记述有“骑士兽”或拥有“黑军”特征的卡牌加入手牌，1张记述有“骑士兽”或拥有“黑军”特征的卡牌置于我方驯兽师的下方。剩余的卡牌放回到卡组最下方。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_deletion(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Reboot)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Twilight]-trait card (eligible).
    static TWILIGHT: CardDef = CardDef {
        number: "T-TW",
        name: "Twilightmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::TWILIGHT],
        ..CardDef::EMPTY
    };
    // A [Knightmon]-text card (name-proxied via an alias, like BT18-083's test) — eligible.
    static KNIGHT: CardDef = CardDef {
        number: "T-K",
        name: "スカルナイトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        also_named: &["Knightmon Squad"],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "秋山遼",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Deletion]: opponent deletes Monitamon in battle. Reveal 3 (2 eligible), ADD 1 to hand AND
    // place the OTHER FACE-UP under the Tamer; the filler returns to the deck bottom.
    #[test]
    fn on_deletion_adds_to_hand_and_places_under_tamer() {
        let reg = Registry::new(vec![&CARD, &TWILIGHT, &KNIGHT, &FILLER, &TAMER, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — p1 attacks and deletes p0's Monitamon
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 40;
        let mut moni = inst(1, &["BT19-055"]);
        moni.suspended = true; // the attack target
        g.players[0].battle.push(moni);
        g.players[0].battle.push(inst(2, &["T-TAM"])); // a Tamer to place under
        // tail = top: revealed 3 = TW(o0), KNIGHT(o1), FILL(o2).
        g.players[0].deck = vec!["T-FILL".into(), "T-K".into(), "T-TW".into()];
        g.players[1].battle.push(inst(10, &["T-ATK"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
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
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    e.answer_choice(greedy_role_answer(&roles))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // Clause 1: the first eligible (TW) went to hand.
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-TW".to_string()),
            "an eligible card was added to hand"
        );
        // Clause 2: the OTHER eligible (KNIGHT) is FACE UP under the Tamer (public stack, not store).
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("tamer");
        assert!(
            tamer.stack().iter().any(|x| x == "T-K"),
            "the second eligible card was placed FACE UP under the Tamer"
        );
        assert!(
            tamer.stored_facedown().is_empty(),
            "the placement is face up (public), not the ST23 face-down store"
        );
        // The filler returned to the deck bottom; the placed card left the deck.
        assert!(
            !c.players[0].deck.iter().any(|x| x == "T-K"),
            "the placed card left the deck"
        );
    }

    // Q3114: only 1 eligible card revealed → it goes to HAND, nothing placed under the Tamer.
    #[test]
    fn one_eligible_goes_to_hand_only() {
        let reg = Registry::new(vec![&CARD, &TWILIGHT, &FILLER, &TAMER, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 40;
        let mut moni = inst(1, &["BT19-055"]);
        moni.suspended = true;
        g.players[0].battle.push(moni);
        g.players[0].battle.push(inst(2, &["T-TAM"]));
        // Only 1 eligible (TW); the other two are fillers.
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-TW".into()];
        g.players[1].battle.push(inst(10, &["T-ATK"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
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
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    e.answer_choice(greedy_role_answer(&roles))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-TW".to_string()),
            "the lone eligible went to hand"
        );
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("tamer");
        assert_eq!(
            tamer.stack(),
            vec!["T-TAM".to_string()],
            "nothing placed under the Tamer (Q3114)"
        );
    }

    // Inherited ＜Reboot＞: a buried Monitamon grants the carrier ＜Reboot＞; as the top it does not.
    #[test]
    fn inherited_reboot() {
        let reg = Registry::new(vec![&CARD, &KNIGHT]);
        let mut g = Game::new();
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT19-055", "T-K"])); // top = T-K, under = Monitamon
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Reboot),
            "buried → ＜Reboot＞"
        );
        g.players[0].battle.clear();
        g.players[0].battle.push(inst(2, &["BT19-055"])); // Monitamon as the active top
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::Reboot),
            "the ＜Reboot＞ icon is inherited-only"
        );
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Reboot);
    }
}
