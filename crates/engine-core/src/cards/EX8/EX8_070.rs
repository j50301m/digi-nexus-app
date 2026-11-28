//! EX8-070 Zofr Kabus（ゾフルカーブース） — Black Option, play cost 2, [LIBERATOR].
//! [Effect]
//!   [Main] By trashing any 1 digivolution card of 1 of your Digimon with the [Mineral] or [Rock]
//!     trait, until the end of your opponent's turn, that Digimon gains ＜Collision＞, ＜Piercing＞ and
//!     ＜Reboot＞, your opponent's effects can't return it to hands or decks, and it gets +3000 DP.
//! [Inherited] (none — Options have no inherited box)
//! [Security] [Security] Delete 1 of your opponent's Digimon with the lowest play cost.
//!
//! Whole-card ownership. Boxes:
//!
//! References: §15-7-2, §15-7-4.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex8_070::LOWEST_DELETE;
use crate::decision::prompt::catalog::ex8_070::MAIN_GATE;
use crate::decision::prompt::catalog::ex8_070::TRASH_DV_PICK;

/// Ruling 56 / Q843: `None` = this Digimon has NO play cost, so it is not in the comparison at all
/// (it can neither be the lowest nor drag the lowest down to 0).
fn eff_play_cost(ctx: &Ctx, iid: Iid) -> CardNumber<i32> {
    ctx.game.effective_play_cost(ctx.registry, &iid)
}

/// A field [Mineral]- or [Rock]-trait Digimon controlled by the caster.
fn is_mineral_or_rock(ctx: &Ctx, iid: Iid) -> bool {
    top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| {
        d.is_digimon()
            && (crate::card_query::catalog::ex8_070::TRAIT_EXACT_1.matches(&d)
                || crate::card_query::catalog::ex8_070::TRAIT_EXACT_2.matches(&d))
    })
}

/// `[Main]`: pay a dv-card trash of a chosen [Mineral]/[Rock] Digimon, then empower that Digimon.
static MAIN_EMPOWER_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&MAIN_GATE),
    payment: CostPlan::One(CostPart::TrashMatchingDigivolution {
        hosts: |ctx| {
            ctx.all_digimons(Filter::your_digimon())
                .into_iter()
                .filter(|iid| is_mineral_or_rock(ctx, iid.clone()))
                .collect()
        },
        accept: None,
        count: CostCardCount::Exact(1),
        prompt: &TRASH_DV_PICK,
        auto_all: false,
    }),
    benefit: &EffectStage::Process(|ctx, input| {
        let dur = until_their_turn_end(ctx);
        let Some(target) = input.paid().and_then(|p| p.field_target(0)) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![
            Op::GrantKeyword {
                targets: vec![target.clone()],
                keyword: Kw::Collision,
                duration: dur.clone(),
            },
            Op::GrantKeyword {
                targets: vec![target.clone()],
                keyword: Kw::Piercing,
                duration: dur.clone(),
            },
            Op::GrantKeyword {
                targets: vec![target.clone()],
                keyword: Kw::Reboot,
                duration: dur.clone(),
            },
            // "your OPPONENT's effects can't return it to hands or decks" — opponent-source scoped.
            Op::GrantImmunity {
                targets: vec![target.clone()],
                immunity: Immunity::ReturnByOpponentEffects,
                duration: dur.clone(),
            },
            Op::ModifyDp {
                iid: target,
                delta: 3000,
                duration: dur,
            },
        ]))
    }),
});

/// `[Security]`: delete 1 opponent Digimon with the lowest play cost.
fn security_delete(ctx: &Ctx) -> RunResult {
    delete_one_lowest_opponent(ctx, eff_play_cost, &LOWEST_DELETE)
}

pub static CARD: CardDef = CardDef {
    number: "EX8-070",
    name: "ゾフルカーブース",
    card_type: CardType::Option,
    colors: &[Color::Black],
    play_cost: CardNumber::new(2),
    traits: &[crate::TypeTrait::LIBERATOR],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Delete 1 of your opponent’s Digimon with the lowest play cost.",
                "【セキュリティ】最も登場コストの低い相手のデジモン1体を消滅させる。",
                "【安全區】消滅對方1隻登場消耗值最低的數碼寶貝。",
                "【安防】消灭对方1只登场费用最低的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] By trashing any 1 digivolution card of 1 of your Digimon with the [Mineral] or [Rock] trait, until the end of your opponent's turn, that Digimon gains ＜Collision＞, ＜Piercing＞ and ＜Reboot＞, your opponent's effects can't return it to hands or decks, and it gets +3000 DP.",
                "【メイン】特徴に「鉱物型」/「鉱石型」を持つ自分のデジモン1体の進化元を選んで1枚破棄することで、相手のターン終了まで、そのデジモンは≪衝突≫と≪貫通≫と≪再起動≫を得て、相手の効果で手札/デッキに戻らず、DP+3000。",
                "【主要】選擇並廢除1張我方1隻擁有「礦物型」/「礦石型」特徵的數碼寶貝進化元卡，在對方回合結束前，該數碼寶貝獲得《衝突》和《貫通》和《再起動》、不會因對方的效果而放回手牌/卡組、DP值+3000。",
                "【主要】可选择并丢弃我方1只拥有“矿物型”/“矿石型”特征的数码宝贝的1张进化源，直到对方的回合结束为止，该数码宝贝获得《冲突》《贯通》和《重启》效果，不会因对方的效果被放回到手牌/卡组，DP+3000。",
            ),
        },
    ],
    effects: &[
        Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            stages: &MAIN_EMPOWER_STAGES,
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_delete(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Mineral]-trait Lv.4 host over a lower card (so it has 1 dv card to pay with).
    static MINERAL4: CardDef = CardDef {
        number: "T-MIN4",
        name: "Mineral4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::MINERAL],
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-UND",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A non-[Mineral]/[Rock] Digimon — not a legal benefiter.
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static CHEAP: CardDef = CardDef {
        number: "T-CHEAP",
        name: "Cheapmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static PRICEY: CardDef = CardDef {
        number: "T-PRICEY",
        name: "Priceymon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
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

    // [Main]: pay a dv-card trash of a [Mineral] Digimon, then it gains the keywords, immunity, +DP.
    #[test]
    fn main_trashes_dv_and_empowers() {
        let reg = Registry::new(vec![&CARD, &MINERAL4, &UNDER, &PLAIN]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-UND", "T-MIN4"])); // [Mineral] top, 1 dv card
        g.players[0].battle.push(inst(2, &["T-PLAIN"])); // not [Mineral]/[Rock]
        g.players[0].hand = vec!["EX8-070".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r =
                match e.decision().expect("d").kind.selection_kind().clone() {
                    DecisionKind::ChooseCards {
                        options, locations, ..
                    } => {
                        assert_eq!(options, vec!["T-UND".to_string()]);
                        assert_eq!(locations.len(), 1);
                        assert!(locations[0].as_ref().is_some_and(
                            |location| location.iid == 1 && location.position == Some(0)
                        ));
                        e.answer_choice(Answer::Indices(vec![0]))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Bool(true)),
                };
        }
        let c = e.committed();
        // The dv card was trashed (only the top remains).
        let target = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("target");
        assert_eq!(
            target.stack(),
            vec!["T-MIN4".to_string()],
            "the dv card was trashed as cost"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-UND"),
            "the dv card is in the trash"
        );
        // The grant landed: keywords + immunity + +3000 DP.
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Collision),
            "＜Collision＞ granted"
        );
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Piercing),
            "＜Piercing＞ granted"
        );
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Reboot),
            "＜Reboot＞ granted"
        );
        assert!(
            crate::collect_modifiers(c, &reg, 1)
                .contains(&Modifier::Immune(Immunity::ReturnByOpponentEffects)),
            "opponent-return immunity granted"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            8000,
            "+3000 DP granted (5000 base)"
        );
    }

    // REVERT-PROOF §15-7-2: with no [Mineral]/[Rock] Digimon bearing a dv card, the whole clause is
    // skipped — no trash, no grant.
    #[test]
    fn main_skips_without_payable_target() {
        let reg = Registry::new(vec![&CARD, &MINERAL4, &PLAIN]);
        let mut g = base_game();
        // A [Mineral] Digimon with NO dv card (unpayable), plus a non-[Mineral] Digimon.
        g.players[0].battle.push(inst(1, &["T-MIN4"]));
        g.players[0].battle.push(inst(2, &["T-PLAIN"]));
        g.players[0].hand = vec!["EX8-070".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().all(|x| x != "T-MIN4"),
            "nothing trashed as cost"
        );
        assert!(
            !crate::has_keyword(c, &reg, 1, Property::Collision),
            "no grant without a payable target"
        );
        assert_eq!(crate::effective_dp(c, &reg, 1), 5000, "no +DP");
    }

    // §15-7-4: declining the gate trashes no digivolution card and grants nothing.
    #[test]
    fn declining_the_main_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &MINERAL4, &UNDER, &PLAIN]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-UND", "T-MIN4"]));
        g.players[0].hand = vec!["EX8-070".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)), // decline the gate
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().len()),
            Some(2),
            "the digivolution card stayed on the stack"
        );
        assert!(
            !crate::has_keyword(c, &reg, 1, Property::Collision),
            "nothing was granted"
        );
    }

    // [Security]: delete the lowest-play-cost opponent Digimon (a tie forces a labeled pick).
    #[test]
    fn security_deletes_lowest_cost() {
        let reg = Registry::new(vec![&CARD, &CHEAP, &PRICEY]);
        let mut g = base_game();
        g.turn = 1; // p1 attacks p0's security
        g.memory = -3; // memory is p0-relative; on p1's turn it must be on p1's side, else §16-16
        // turn_should_end() makes the attack illegal (base_game sets +3 for p0 turns)
        g.next_iid = 70;
        g.players[1].battle.push(inst(1, &["T-PRICEY"])); // a DP-bearing attacker
        g.players[0].security = vec!["EX8-070".into()];
        // p0's opponent is p1 — give p1 the delete targets.
        g.players[1].battle.push(inst(20, &["T-CHEAP"])); // cost 2 (lowest)
        g.players[1].battle.push(inst(21, &["T-PRICEY"])); // cost 9
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "the lowest-play-cost opponent Digimon was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 21),
            "the pricier one survives"
        );
    }
}
