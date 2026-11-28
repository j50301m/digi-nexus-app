//! BT19-008 Shoutmon（シャウトモン） — Red/Yellow Digimon / Lv.3 / DP 1000 / play 4 / Rookie / Data /
//!   [Mini Dragon]/[Xros Heart].
//! Digivolve: Red/Yellow Lv.2: Cost 1.
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.2 w/[Xros Heart] trait: Cost 0
//!         [On Play] This Digimon may digivolve into [OmniShoutmon] under your Tamers without paying
//!           the cost.
//!         [On Deletion] Reveal the top 3 cards of your deck. Play 1 Tamer card with the [Xros Heart]
//!           trait among them without paying the cost. Return the rest to the bottom of the deck.
//!           Then, ＜Save＞.
//! Inherited: [Your Turn] This Digimon with the [Xros Heart] trait gains ＜Rush＞.
//! Security: (none)
//! Q&A:
//!   Q3062: this effect cannot ignore Shoutmon DX's digivolution requirements.
//!   Q3063: after the [On Deletion] plays a Tamer, the "then ＜Save＞" may place THIS card under THAT
//!          just-played Tamer.

use crate::card_query::catalog::bt19_008 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_008::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt19_008::DIGIVOLVE_PICK;

/// "1 Tamer card with the [Xros Heart] trait" (the [On Deletion] reveal-play predicate).
fn xros_heart_tamer(d: &impl CardTraits) -> bool {
    d.is_tamer_card() && crate::card_query::catalog::bt19_008::TRAIT_EXACT_1.matches(&d)
}

/// `[On Play]`: optionally digivolve this Shoutmon INTO an [OmniShoutmon] stored under a Tamer for
/// cost 0 (the printed digivolution line must accept this Shoutmon's top).
fn on_play_digivolve_into_omni(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // Under-Tamer [OmniShoutmon] cards whose digivolution line accepts this Shoutmon's top.
    let locations = ctx
        .under_tamer_digivolution_candidates(&me, |d| query::NAME_EXACT_OMNISHOUTMON.matches(&d));
    if locations.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DIGIVOLVE_GATE, |ctx| {
        let Some(card) = ctx
            .choose_under_locations_prompt(&locations, (1, 1), &DIGIVOLVE_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::DigivolveFromUnderTamer {
            target: me,
            card,
            payment: Payment::WithoutPaying,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// `[On Deletion]`: reveal top 3, play a [Xros Heart] Tamer free (rest to deck bottom), then ＜Save＞.
fn on_deletion(ctx: &Ctx) -> RunResult {
    // 「登場させる」: the play is mandatory when a [Xros Heart] Tamer is revealed; the rest goes
    // to the deck bottom. "Then, ＜Save＞" runs on the board the play left, so the Tamer this
    // effect just played is a host (Q3063).
    reveal_then_play_one(
        ctx,
        3,
        RevealRest::DeckBottom,
        true,
        xros_heart_tamer,
        |ctx| {
            Ok(Outcome::Sequence(
                save_on_deletion_step(ctx)?.into_iter().collect(),
            ))
        },
    )
}

/// inherited `[Your Turn]` ＜Rush＞ while the carrier has the [Xros Heart] trait.
fn rush_while_xros_heart_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card()
        .is_some_and(|d| crate::card_query::catalog::bt19_008::TRAIT_EXACT_1.matches(&d))
}

pub static CARD: CardDef = CardDef {
    number: "BT19-008",
    name: "シャウトモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.2 w/[Xros Heart] trait: Cost 0.
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["クロスハート"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MINI_DRAGON, crate::TypeTrait::XROS_HEART],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] This Digimon may digivolve into [OmniShoutmon] under your Tamers without paying the cost.",
                "【登場時】このデジモンを自分のテイマーの下の「オメガシャウトモン」にコストを支払わずに進化できる。",
                "【登場時】此數碼寶貝不需耗費消耗值即可進化成我方馴獸師下面的「奧米加咆哮獸」。",
                "【登场时】可以不支付费用将此数码宝贝进化成我方驯兽师下方的“奥米加高吼兽”。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] Reveal the top 3 cards of your deck. Play 1 Tamer card with the [Xros Heart] trait among them without paying the cost. Return the rest to the bottom of the deck. Then, ＜Save＞.",
                "【消滅時】自分のデッキの上から3枚オープンする。その中の特徴に「クロスハート」を持つテイマーカード1枚をコストを支払わずに登場させる。残りはデッキの下に戻す。その後、≪セーブ≫。",
                "【消滅時】從我方卡組最上面翻開3張卡片。其中1張擁有「Xros Heart」特徵的馴獸師卡不需耗費消耗值即可登場。其餘卡片放回卡組下面。之後，《儲存》。",
                "【消灭时】翻开我方卡组最上方的3张卡牌。不支付费用登场其中1张拥有“Xros Heart”特征的驯兽师卡牌。剩余的卡牌放回到卡组最下方。此后，《保存》。",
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
                run: |ctx| on_play_digivolve_into_omni(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: rush_while_xros_heart_condition,
            grants: &[Modifier::Keyword(Property::Rush)],
        },
    }],
    prints_save: true,
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // An [OmniShoutmon] whose digivolve line accepts a Lv.3 [Shoutmon] (name_exact "シャウトモン", cost 4).
    static OMNI: CardDef = CardDef {
        number: "T-OMNI",
        name: "オメガシャウトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red, Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::DRAGONKIN, crate::TypeTrait::XROS_HEART],
        digivolve: &[DigivolveReq {
            name_exact: Some("シャウトモン"),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "工藤タイキ",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static XH_TAMER: CardDef = CardDef {
        number: "T-XHT",
        name: "Xros Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::XROS_HEART],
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
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: a Shoutmon digivolves into an [OmniShoutmon] stored under a Tamer for cost 0.
    #[test]
    fn on_play_digivolves_into_under_tamer_omni() {
        let reg = Registry::new(vec![&CARD, &OMNI, &TAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT19-008".into()];
        // A Tamer with an [OmniShoutmon] stored UNDER it.
        g.players[0].battle.push(inst(1, &["T-OMNI", "T-TAM"]));
        g.players[0].deck = vec!["T-FILL".into(); 3]; // §8-1-3 draw for the digivolve
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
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
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // The just-played Shoutmon (a NEW instance) became the source under OmniShoutmon.
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-OMNI")
                    && i.stack().iter().any(|x| x == "BT19-008")),
            "Shoutmon digivolved into the under-Tamer OmniShoutmon"
        );
        // The Tamer no longer carries the OmniShoutmon.
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("tamer");
        assert_eq!(
            tamer.stack().len(),
            1,
            "the under-Tamer OmniShoutmon left the Tamer's stack"
        );
    }

    // [On Deletion]: reveal 3, play a [Xros Heart] Tamer free (rest to bottom), then ＜Save＞ this card
    // under a pre-existing Tamer.
    #[test]
    fn on_deletion_plays_xros_tamer_and_saves() {
        let reg = Registry::new(vec![&CARD, &XH_TAMER, &TAMER, &FILLER, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — p1 attacks and deletes p0's Shoutmon
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 40;
        // Shoutmon on the field (unsuspended buried? — make it the suspended attack target).
        let mut shout = inst(1, &["BT19-008"]);
        shout.suspended = true;
        g.players[0].battle.push(shout);
        // A pre-existing Tamer to ＜Save＞ under.
        g.players[0].battle.push(inst(2, &["T-TAM"]));
        // Deck top = a [Xros Heart] Tamer to play (offset 0), then fillers.
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-XHT".into()];
        g.players[1].battle.push(inst(10, &["T-ATK"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut guard = 0;
        let mut saw_new_host = false;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            r = match d.kind.selection_kind().clone() {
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
                DecisionKind::ChooseCards { min, .. } => {
                    assert_eq!(
                        min, 1,
                        "「登場させる」: the play is mandatory once revealed"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                // Q3063: the Tamer this effect just played (iid 40) is a ＜Save＞ host too.
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&40),
                        "the just-played Tamer is offered as a host"
                    );
                    saw_new_host = true;
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(saw_new_host, "＜Save＞ was asked after the play");
        let c = e.committed();
        // The [Xros Heart] Tamer entered play (played from the reveal).
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-XHT")),
            "[Xros Heart] Tamer played from the reveal"
        );
        // ＜Save＞: the deleted Shoutmon is now under the pre-existing Tamer (iid 2), not in the trash.
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("tamer");
        assert!(
            tamer.stack().iter().any(|x| x == "BT19-008"),
            "Shoutmon ＜Save＞d under the Tamer"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "BT19-008"),
            "saved card not left in trash"
        );
    }

    // Inherited [Your Turn] ＜Rush＞: a buried Shoutmon ([Xros Heart]) grants the carrier ＜Rush＞ on your turn.
    #[test]
    fn inherited_rush_while_xros_heart() {
        let reg = Registry::new(vec![&CARD, &OMNI]);
        let mut g = Game::new();
        g.turn = 0; // your turn
        g.next_iid = 30;
        // Top = OmniShoutmon ([Xros Heart]), under = Shoutmon → ＜Rush＞ granted.
        g.players[0].battle.push(inst(1, &["BT19-008", "T-OMNI"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Rush),
            "[Xros Heart] top → ＜Rush＞"
        );
    }
}
