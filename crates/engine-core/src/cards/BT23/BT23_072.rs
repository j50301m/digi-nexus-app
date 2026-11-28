//! BT23-072 King Drasil_7D6.
//! digimon; white; play cost 6; level none; DP 9000.
//! Traits: 9000, CS.
//! Form: Mega. Attribute: Unknown.
//! Digivolve:
//! None.
//! Effect:
//! {Hand} [Main] By paying 3 cost and placing this card as the bottom digivolution card of your [King Drasil_7D6] or [Mother Eater] in the breeding area, ＜Draw 1＞.[All Turns] When any of your Digimon with the [Royal Knight] or [CS] trait are played, by suspending this Digimon, 1 of the played Digimon gains ＜Rush＞, ＜Raid＞, ＜Reboot＞ and ＜Blocker＞ until your opponent's turn ends.
//! Inherited:
//! {Breeding} [Start of Your Main Phase] If this Digimon has 6 or more digivolution cards, you may play 1 Digimon card with [King Drasil] in its name from its digivolution cards without paying the cost.
//! Security:
//! None.

use crate::card_query::catalog::bt23_072 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt23_072::PLAYED_RUSH_PICK;

use crate::decision::prompt::catalog::bt23_072::HAND_MAIN_GATE;
use crate::decision::prompt::catalog::bt23_072::HOST_PICK;
use crate::decision::prompt::catalog::bt23_072::PLAY_GATE;
use crate::decision::prompt::catalog::bt23_072::PLAY_PICK;
use crate::decision::prompt::catalog::bt23_072::SUSPEND_GATE;

/// Your breeding-area hosts whose TOP is [King Drasil_7D6] or [Mother Eater] (Q5345 gate).
fn breeding_hosts(ctx: &Ctx) -> Vec<Iid> {
    ctx.game
        .breeding(ctx.controller)
        .filter(|i| {
            field_top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| {
                d.matches_name(&query::NAME_EXACT_1) || d.matches_name(&query::NAME_EXACT_2)
            })
        })
        .map(|i| i.iid())
        .collect()
}

/// The {Hand}[Main] legality condition (Q5345: no breeding host → not declarable).
fn hand_main_ready(ctx: &Ctx) -> bool {
    !breeding_hosts(ctx).is_empty()
}

/// `{Hand}[Main]`: pay 3 + place this card as the breeding host's BOTTOM digivolution card → Draw 1.
static HAND_MAIN_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&HAND_MAIN_GATE),
    payment: CostPlan::Prepared(IndependentCosts::new(
        CostStep::pay_memory(3),
        CostStep::place_hand(breeding_hosts, &HOST_PICK, true, true),
    )),
    benefit: &EffectStage::Process(|ctx, _input| {
        {
            Ok(Outcome::Sequence(vec![Op::Draw {
                player: ctx.controller,
                n: 1,
            }]))
        }
    }),
});

/// `[All Turns]` (`When::WhenPlayed`): a [Royal Knight]/[CS] Digimon of yours was played (self-play
/// included, Q5347) — by suspending this Digimon, it gains 4 keywords until the opponent's turn ends.
fn on_rk_cs_played_grant_trigger(ctx: &Ctx) -> bool {
    ctx.event.digimon_plays().any(|play| {
        let &CardPlayFacts {
            ref iid, player, ..
        } = play.receipt();
        if player != ctx.controller {
            return false; // "your Digimon"
        }
        let qualifies = top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| {
            d.is_digimon()
                && (crate::card_query::catalog::bt23_072::TRAIT_EXACT_ROYAL_KNIGHT.matches(&d)
                    || crate::card_query::catalog::bt23_072::TRAIT_EXACT_CS.matches(&d))
        });
        if !qualifies {
            return false;
        }
        true
    })
}

const ON_RK_CS_PLAYED_GRANT_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };

        // §15-7-2 payability: this Digimon must be able to suspend.
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) || false {
            return false;
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let subjects: Vec<Iid> = ctx
                .event
                .digimon_plays()
                .filter(|play| {
                    play.player == ctx.controller
                        && play.facts.as_ref().is_some_and(|facts| {
                            facts.matches_trait(&query::TRAIT_EXACT_ROYAL_KNIGHT)
                                || facts.matches_trait(&query::TRAIT_EXACT_CS)
                        })
                })
                .map(|play| play.iid.clone())
                .collect();
            let dur = until_their_turn_end(ctx);

            let selected = pick_one_surviving_member(ctx, subjects, &PLAYED_RUSH_PICK)?;

            Ok(Outcome::Sequence(
                [Kw::Rush, Kw::Raid, Kw::Reboot, Kw::Blocker]
                    .into_iter()
                    .map(|keyword| Op::GrantKeyword {
                        targets: selected.iter().cloned().collect(),
                        keyword,
                        duration: dur.clone(),
                    })
                    .collect(),
            ))
        }),
    }),
};

/// Inherited `{Breeding}[Start of Your Main Phase]`: ≥6 digivolution cards → may play 1 [King
/// Drasil]-named DIGIMON card from the host's digivolution cards for free.
fn breeding_start_of_main_play(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Start of YOUR Main Phase]
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "this Digimon" = the breeding host carrying this card; count its digivolution cards
    // (face-up under-cards + face-down digivolution, the BT22-007 counting idiom).
    let Some((p, zone, ix)) = crate::find_field_instance(ctx.game, &me) else {
        return Ok(Outcome::Nothing);
    };
    let host_inst = match zone {
        FieldZone::Battle => ctx.game.battle(p).nth(ix),
        FieldZone::Breeding => ctx.game.breeding(p).nth(ix),
    };
    let Some(host_inst) = host_inst else {
        return Ok(Outcome::Nothing);
    };
    let dv_count = host_inst.digivolution_len();
    if dv_count < 6 {
        return Ok(Outcome::Nothing);
    }
    // "1 Digimon card with [King Drasil] in its name" — a DIGIMON-typed under-card, name-CONTAINS
    // (the BT13-007 Digi-Egg shares the name but is not a Digimon card).
    let cands: Vec<(usize, CardId)> = host_inst
        .under_cards_with_ids(ctx.registry)
        .filter(|(_, _source_id, d)| {
            d.printed_card_type() == CardType::Digimon && query::PRINTED_1.matches(d)
        })
        .map(|(i, source_id, _d)| (i, source_id.to_string()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let locations: Vec<_> = cands
            .iter()
            .map(|(position, _)| (me.clone(), *position))
            .collect();
        let Some(selected) = ctx
            .for_play(
                ctx.controller,
                CardZone::Under,
                ctx.choose_under_locations_prompt(&locations, (1, 1), &PLAY_PICK),
            )?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };

        Ok(Outcome::Sequence(vec![Op::PlayUnderCardAsDigimon {
            card: selected,
            payment: Payment::WithoutPaying,
            trigger_on_play: true,
            then_grant: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT23-072",
    name: "イグドラシル_7D6",
    card_type: CardType::Digimon,
    attribute: Attribute::Unknown,
    colors: &[Color::White],
    form: Form::Mega,
    dp: CardNumber::new(9000),
    play_cost: CardNumber::new(6),
    traits: &[crate::TypeTrait::TYPE_9000, crate::TypeTrait::CS],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Hand} [Main]",
                "{手札}【メイン】",
                "｛手牌｝【主要】",
                "{手牌}【主要】",
            )),
            text: PromptText::new(
                "{Hand} [Main] By paying 3 cost and placing this card as the bottom digivolution card of your [King Drasil_7D6] or [Mother Eater] in the breeding area, ＜Draw 1＞.",
                "{手札}【メイン】3コスト支払い、このカードを育成エリアの自分の「イグドラシル_7D6」/「マザー・イーター」の進化元の下に置くことで、≪1ドロー≫。",
                "｛手牌｝【主要】耗費消耗值3，將這張卡片放置在我方育成區「世界樹＿7D6」/「母體・侵蝕者」的進化元下面，《1抽》。",
                "{手牌}【主要】可支付3费用，然后将此卡牌置于我方养成区中的“世界树_7D6”/“侵食者母体”的进化源最下方，并《抽1张卡》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "{Breeding} [Start of Your Main Phase]",
                "{育成}【自分のメインフェイズ開始時】",
                "{育成}【我方主要階段開始時】",
                "{养成}【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "{Breeding} [Start of Your Main Phase] If this Digimon has 6 or more digivolution cards, you may play 1 Digimon card with [King Drasil] in its name from its digivolution cards without paying the cost.",
                "{育成}【自分のメインフェイズ開始時】このデジモンの進化元が6枚以上なら、このデジモンの進化元から、名称に「イグドラシル」を含むデジモンカード1枚をコストを支払わずに登場できる。",
                "{育成}【我方主要階段開始時】若此數碼寶貝的進化元卡有6張以上，從此數碼寶貝的進化元中，1張名稱包含「世界樹」的數碼寶貝卡不需耗費消耗值即可登場。",
                "{养成}【我方的主要阶段开始时】若此数码宝贝持有6张或更多进化源，则可以从此数码宝贝的进化源中，不支付费用登场1张名称中包含“世界树”的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When any of your Digimon with the [Royal Knight] or [CS] trait are played, by suspending this Digimon, 1 of the played Digimon gains ＜Rush＞, ＜Raid＞, ＜Reboot＞ and ＜Blocker＞ until your opponent's turn ends.",
                "【お互いのターン】特徴に「ロイヤルナイツ」/「CS」を持つ自分のデジモンが登場したとき、このデジモンをレストさせることで、相手のターン終了まで、登場したデジモン1体は≪速攻≫と≪突進≫と≪再起動≫と≪ブロッカー≫を得る。",
                "【雙方回合】我方擁有「皇家騎士」/「CS」特徵的數碼寶貝登場時，使此數碼寶貝休息，在對方回合結束前，1隻登場的數碼寶貝獲得《速攻》和《突進》和《再起動》和《格擋》。",
                "【双方的回合】当我方拥有“皇家骑士”/“CS”特征的数码宝贝登场时，可将此数码宝贝转换为休息状态，直到对方的回合结束为止，其中1只登场的数码宝贝获得《速攻》《突进》《重启》和《阻挡者》效果。",
            ),
        },
    ],
    effects: &[
        Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: Some(EffectCondition::AtActivation(hand_main_ready)),
            stages: &HAND_MAIN_STAGES,
        }),
        Effect::staged(
            When::WhenPlayed,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(on_rk_cs_played_grant_trigger)),
                stages: &ON_RK_CS_PLAYED_GRANT_STAGES,
            },
        ),
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Breeding,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| breeding_start_of_main_play(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ME_EGG: CardDef = CardDef {
        number: "T-ME",
        name: "マザー・イーター",
        card_type: CardType::DigiEgg,
        colors: &[Color::White],
        play_cost: CardNumber::new(20),
        traits: &[crate::TypeTrait::CS],
        form: Form::Eater,
        ..CardDef::EMPTY
    };
    static RK3: CardDef = CardDef {
        number: "T-RK3",
        name: "ナイトモン Jr",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(2),
        traits: &[crate::TypeTrait::ROYAL_KNIGHT],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 7;
        g.next_iid = 50;
        g
    }

    // {Hand}[Main]: pay 3 + place under the breeding [Mother Eater] (bottom) + draw 1 (Q5346
    // all-or-nothing behind one gate).
    #[test]
    fn hand_main_pays_places_and_draws() {
        let reg = Registry::new(vec![&CARD, &ME_EGG, &FILL]);
        let mut g = base();
        g.players[0].breeding.push(inst(1, &["T-ME"]));
        g.players[0].hand = vec!["BT23-072".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateHandMain {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(crate::card_test_choices::first_complete_selection(
                &e.decision().unwrap().kind,
            ));
        }
        let c = e.committed();
        assert_eq!(c.memory, 4, "paid 3 cost (7 − 3 = 4)");
        let egg = c.players[0].breeding.first().expect("breeding host");
        assert_eq!(
            egg.stack(),
            vec!["BT23-072".to_string(), "T-ME".to_string()],
            "this card became the BOTTOM digivolution card"
        );
        assert_eq!(
            c.players[0].hand.len(),
            1,
            "placed this card (−1), drew 1 (+1)"
        );
        assert_eq!(c.players[0].deck.len(), 1, "＜Draw 1＞ took a deck card");
    }

    // Q5345: without a breeding [King Drasil_7D6]/[Mother Eater] the activation is not even listed.
    #[test]
    fn hand_main_not_declarable_without_breeding_host() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = base();
        g.players[0].hand = vec!["BT23-072".into()];
        assert!(
            !crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateHandMain {
                    player: 0,
                    hand_idx: 0,
                }),
            "Q5345: no breeding host → no {{Hand}}[Main] declaration"
        );
    }

    // [All Turns] + Q5347: playing this card ITSELF (a [CS] Digimon) triggers its own box — suspend
    // it to grant itself the 4 keywords until the opponent's turn ends.
    #[test]
    fn self_play_triggers_and_grants_keywords() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = base();
        g.players[0].hand = vec!["BT23-072".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        let played = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 50)
            .expect("played");
        assert!(
            played.suspended,
            "the cost suspended this Digimon (Q5347 self-trigger)"
        );
        for kw in [
            Property::Rush,
            Property::Raid,
            Property::Reboot,
            Property::Blocker,
        ] {
            assert!(
                crate::has_keyword(c, &reg, 50, kw),
                "the played Digimon gained {kw:?}"
            );
        }
    }

    // [All Turns]: another [Royal Knight] Digimon is played → suspend King Drasil, the PLAYED
    // Digimon (not the granter) gains the keywords.
    #[test]
    fn rk_play_grants_to_the_played_digimon() {
        let reg = Registry::new(vec![&CARD, &RK3]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT23-072"]));
        g.players[0].hand = vec!["T-RK3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "King Drasil suspended as the cost"
        );
        assert!(
            crate::has_keyword(c, &reg, 50, Property::Blocker),
            "the played [Royal Knight] gained ＜Blocker＞"
        );
        assert!(
            !crate::has_keyword(c, &reg, 1, Property::Raid),
            "the granter itself gains nothing"
        );
    }

    // Inherited {Breeding}[Start of Your Main Phase]: ≥6 digivolution cards → play the buried
    // BT23-072 copy (a [King Drasil]-named DIGIMON card) for free into the battle area.
    #[test]
    fn breeding_plays_buried_king_drasil_at_six() {
        let reg = Registry::new(vec![&CARD, &ME_EGG, &FILL]);
        let mut g = base();
        g.phase = Phase::Breeding; // AdvancePhase → Main fires [Start of Your Main Phase]
        // Breeding stack (bottom→top): BT23-072 + 5 fillers + the egg top = 6 digivolution cards.
        g.players[0].breeding.push(inst(
            1,
            &[
                "BT23-072", "T-FILL", "T-FILL", "T-FILL", "T-FILL", "T-FILL", "T-ME",
            ],
        ));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let d = e.decision().expect("d");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                // The INH play gate — yes; the played copy's own [All Turns] suspend gate — no.
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    e.answer_choice(Answer::Bool(label.as_ref() == Some(&PLAY_GATE)))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["BT23-072".to_string()]),
            "the buried King Drasil_7D6 entered the battle area"
        );
        assert_eq!(
            c.players[0].breeding.first().map(|i| i.stack().len()),
            Some(6),
            "one digivolution card left the breeding stack"
        );
        assert_eq!(c.memory, 7, "played without paying the cost");
    }

    // Below 6 digivolution cards the inherited box does nothing.
    #[test]
    fn breeding_no_play_below_six() {
        let reg = Registry::new(vec![&CARD, &ME_EGG, &FILL]);
        let mut g = base();
        g.phase = Phase::Breeding;
        g.players[0]
            .breeding
            .push(inst(1, &["BT23-072", "T-FILL", "T-FILL", "T-ME"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::AdvancePhase),
            StepResult::Idle,
            "no offer below 6"
        );
        assert!(e.committed().players[0].battle.is_empty());
    }
}
