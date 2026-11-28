//! BT23-034 Sakuyamon（サクヤモン） — Digimon / Yellow / Lv.6 / DP 11000 / play 11 / Mega / Data /
//!   [Shaman]/[Zaxon]/[CS].
//! Digivolve: Yellow Lv.5: Cost 3.
//!   [Special Digivolution Condition] [Digivolve] Lv.5 w/[CS] trait: Cost 3.
//! [Effect]
//!   When this card would be played, if you have a Tamer with the [Zaxon] trait, reduce the play
//!     cost by 5.
//!   [On Play] [When Digivolving] [When Attacking] [Once Per Turn] Until your opponent's turn ends,
//!     1 of their Digimon can't activate [When Digivolving] effects and gets -6000 DP.
//!   [On Deletion] Place this card face up as the bottom security card.
//! [Inherited] (none)
//! [Security] (none)
//!
//! References: Q5282-Q5286, Q5289-Q5292.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_034::TARGET_PICK;

/// "you have a Tamer with the [Zaxon] trait" — a battle-area Tamer top (alias/rule-trait aware).
fn has_zaxon_tamer(ctx: &Ctx) -> bool {
    ctx.game.battle(ctx.controller).any(|i| {
        top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| {
            d.is_tamer() && crate::card_query::catalog::bt23_034::TRAIT_EXACT_1.matches(&d)
        })
    })
}

/// `When::WouldBePlayed`: reduce THIS card's play cost by 5 while a [Zaxon] Tamer is in play.
fn would_be_played_reduce(ctx: &Ctx) -> RunResult {
    let Some((player, card)) = ctx.event.single_play() else {
        return Ok(Outcome::Nothing);
    };
    if *player != ctx.controller || card.as_str() != "BT23-034" || !has_zaxon_tamer(ctx) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::replace(Replace::ReducePlayCost(5)))
}

/// `[On Play]/[When Digivolving]/[When Attacking] [Once Per Turn]`: the SAME opponent Digimon
/// gets the `[When Digivolving]` restriction AND -6000 DP until their turn ends.
fn restrict_and_debuff(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &TARGET_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    let dur = until_their_turn_end(ctx);
    Ok(Outcome::Sequence(vec![
        Op::Restrict {
            iid: target.clone(),
            restriction: Restriction::WhenDigivolvingEffects,
            duration: dur.clone(),
        },
        Op::ModifyDp {
            iid: target,
            delta: -6000,
            duration: dur,
        },
    ]))
}

/// `[On Deletion]`: place this card face up as the bottom security card.
fn on_deletion_to_security(ctx: &Ctx) -> RunResult {
    let owner = ctx.controller;
    // Use the original source; another same-number copy cannot replace it.
    let Some(index) = ctx.source_trash_index() else {
        return Ok(Outcome::Nothing); // not in the trash (degenerate)
    };
    Ok(Outcome::Sequence(vec![Op::ToSecurityFromTrash {
        player: owner,
        index,
        top: false,
        face_up: true,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT23-034",
    name: "サクヤモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[CS] trait: Cost 3.
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::SHAMAN,
        crate::TypeTrait::ZAXON,
        crate::TypeTrait::CS,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn]",
                "【登場時】【進化時】【アタック時】[ターンに1回]",
                "【登場時】【進化時】【攻擊時】［每回合1次］",
                "【登场时】【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn] Until your opponent's turn ends, 1 of their Digimon can't activate [When Digivolving] effects and gets -6000 DP.",
                "【登場時】【進化時】【アタック時】[ターンに1回]相手のターン終了まで、相手のデジモン1体の【進化時】効果は発揮せず、DP-6000。",
                "【登場時】【進化時】【攻擊時】［每回合1次］在對方回合結束前，對方1隻數碼寶貝不會發揮【進化時】效果、DP值-6000。",
                "【登场时】【进化时】【攻击时】[每回合1次]直到对方的回合结束为止，对方的1只数码宝贝不发动【进化时】效果，且其DP-6000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] Place this card face up as the bottom security card.",
                "【消滅時】このカードをセキュリティの下に表向きで置く。",
                "【消滅時】將這張卡片正面朝上放置在安全區下面。",
                "【消灭时】将此卡牌正面朝上置于安防区的最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-registration-0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When this card would be played, if you have a Tamer with the [Zaxon] trait, reduce the play cost by 5.",
                "このカードが登場するとき、特徴に「ザクソン」を持つ自分のテイマーがいるなら、支払う登場コスト-5。",
                "這張卡片登場時，若場上存在我方擁有「ZAXON」特徵的馴獸師，耗費登場消耗值-5。",
                "当此卡牌将要登场时，若我方场上存在拥有“Zaxon”特征的驯兽师，则需支付的登场费用-5。",
            ),
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::WouldBePlayed,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| would_be_played_reduce(ctx),
            },
        ),
        // ST22-05 N5: one box, one OPT key across [On Play]/[When Digivolving]/[When Attacking].
        Effect::new(
            When::WhenPlayedDigivolvingOrAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| restrict_and_debuff(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_to_security(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ZAXON_TAMER: CardDef = CardDef {
        number: "T-ZAX",
        name: "ZaxonTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::ZAXON],
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // An Option that deletes 1 of the user's opponent's Digimon (a deletion driver for p1).
    fn del(ctx: &Ctx) -> RunResult {
        let Some(t) = ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)? else {
            return Ok(crate::OutcomeData::Nothing);
        };
        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
            iid: ctx.game.test_reference(t),
        }]))
    }
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deleter",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| del(ctx),
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.digivolve.len(), 2);
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["CS"] && r.level == Some(5) && r.cost == 3)
        );
    }

    // WouldBePlayed + the triple box: with a [Zaxon] Tamer the play costs 11 − 5 = 6, and the
    // [On Play] pick restricts + debuffs the same target until their turn ends.
    #[test]
    fn zaxon_reduction_and_on_play_restrict_debuff() {
        let reg = Registry::new(vec![&CARD, &ZAXON_TAMER, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-ZAX"]));
        g.players[0].hand = vec!["BT23-034".into()];
        g.players[1].battle.push(inst(20, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![20])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 4, "cost 11 − 5 = 6 paid (10 → 4)");
        let mods = crate::collect_modifiers(c, &reg, 20);
        assert!(
            mods.contains(&Modifier::Restrict(Restriction::WhenDigivolvingEffects)),
            "the picked Digimon can't activate [When Digivolving] effects"
        );
        assert_eq!(crate::effective_dp(c, &reg, 20), 6000, "12000 - 6000");
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 20)
            .expect("opp");
        assert!(
            opp.buffs()
                .iter()
                .all(|b| matches!(b.duration, crate::DurationData::UntilNextTurn)),
            "fired on your turn → until the OPPONENT's turn ends"
        );
    }

    // No [Zaxon] Tamer → the full cost 11 is paid.
    #[test]
    fn full_cost_without_zaxon_tamer() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 12;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT23-034".into()];
        g.players[1].battle.push(inst(20, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![20]));
        }
        assert_eq!(e.committed().memory, 1, "full cost 11 paid (12 → 1)");
    }

    // [On Deletion]: the deleted Sakuyamon is placed FACE UP as the BOTTOM security card.
    #[test]
    fn on_deletion_places_face_up_bottom_security() {
        let reg = Registry::new(vec![&CARD, &OPP, &DELETER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT23-034"]));
        g.players[0].security = vec!["T-OPP".into()];
        g.players[1].battle.push(inst(20, &["T-OPP"])); // the §4-22 red colour source
        g.players[1].hand = vec!["T-DEL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].trash.iter().any(|t| t == "BT23-034"),
            "the card left the trash"
        );
        assert_eq!(c.players[0].security.len(), 2);
        let bottom = c.players[0].security.first().expect("bottom");
        assert_eq!(
            bottom.card, "BT23-034",
            "placed as the BOTTOM security card"
        );
        assert!(bottom.faceup, "placed FACE UP");
    }
}
