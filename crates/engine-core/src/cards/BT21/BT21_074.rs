//! BT21-074 Satellamon（サテラモン） — Digimon / Purple·Black / Lv.5 / DP 7000 / play 7 / Ult./Appmon / Navi / [GPS].
//! Digivolve: 紫黒 Lv.4から4; 全 超から4 (rainbow circle; no color restriction).
//! [Effect]
//!   [On Play] [When Digivolving] By placing 1 [Appmon] or [Three Musketeers] trait card from your hand
//!     or trash as any of your Digimon's bottom digivolution card, until your opponent's turn ends,
//!     their effects can't return that Digimon to hands or decks or affect it with ＜De-Digivolve＞
//!     effects.
//!   [When Digivolving] [When Attacking] [Once Per Turn] By trashing 1 card with the [Appmon] or [Three
//!     Musketeers] trait from your Digimon's digivolution cards, ＜De-Digivolve 1＞ 1 of your opponent's
//!     Digimon.
//!   [Link DP] +4000 DP
//! [Link Effect]
//!   ＜Link＞ [Appmon] trait: Cost 3
//!   [When Linking] Delete 1 of your opponent's level 4 or lower Digimon.
//! [Security] (none)
//!
//! References: Q4584, §15-7, §15-7-5.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_074::DEDIGIV_GATE;
use crate::decision::prompt::catalog::bt21_074::DEDIGIV_PICK;
use crate::decision::prompt::catalog::bt21_074::DEDIGIV_TRASH_PICK;
use crate::decision::prompt::catalog::bt21_074::HOST_PICK;
use crate::decision::prompt::catalog::bt21_074::LINK_DELETE;
use crate::decision::prompt::catalog::bt21_074::PLACE_GATE;
use crate::decision::prompt::catalog::bt21_074::PLACE_PICK;

/// "a card with the [Appmon] or [Three Musketeers] trait" (the TRAIT — any card type, per "1 card").
fn appmon_or_3m_trait(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::bt21_074::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt21_074::TRAIT_EXACT_2.matches(&d)
}

static ON_PLAY_OR_DIGIVOLVING_PLACE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PLACE_GATE),
    payment: CostPlan::One(CostPart::PlaceOwnCardsUnder {
        distinct_numbers: false,
        sources: CostPlacementSources::Zones(CostCardSources::HandOrTrash),
        accept: appmon_or_3m_trait,
        count: CostCardCount::Exact(1),
        pick: CostMixedCardPick::Together(&PLACE_PICK),
        host: CostPlacementHost::Field {
            candidates: |ctx| ctx.all_digimons(Filter::your_digimon()),
            prompt: &HOST_PICK,
            auto_single: true,
        },
        position: CostPlacementPosition::Bottom,
    }),
    benefit: &EffectStage::Process(|ctx, input| {
        let Some(host) = input.paid().and_then(|paid| paid.placement_host(0)) else {
            return Ok(Outcome::Nothing);
        };
        let dur = until_their_turn_end(ctx);
        {
            Ok(Outcome::Sequence(vec![
                Op::GrantImmunity {
                    targets: vec![host.clone()],
                    immunity: Immunity::ReturnByOpponentEffects,
                    duration: dur.clone(),
                },
                Op::GrantImmunity {
                    targets: vec![host],
                    immunity: Immunity::DeDigivolveByOpponentEffects,
                    duration: dur,
                },
            ]))
        }
    }),
});

static DIGIVOLVING_OR_ATTACKING_DEDIGIVOLVE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&DEDIGIV_GATE),
    payment: CostPlan::One(CostPart::TrashMatchingDigivolution {
        hosts: |ctx| ctx.all_digimons(Filter::your_digimon()),
        accept: Some(appmon_or_3m_trait),
        count: CostCardCount::Exact(1),
        prompt: &DEDIGIV_TRASH_PICK,
        auto_all: true,
    }),
    benefit: &EffectStage::Process(|ctx, _input| {
        // §15-7-2 / §15-8-3-7: the ＜De-Digivolve 1＞ targets are read, and chosen, on the
        // post-cost board.
        let opp = ctx.all_digimons(Filter::opponent_digimon());
        if opp.is_empty() {
            return Ok(Outcome::Nothing);
        }
        let Some(target) = ctx
            .pick_from_iids_prompt(opp, 1, 1, &DEDIGIV_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::DeDigivolve {
            iid: target,
            max: 1,
        }]))
    }),
});

fn when_linking_delete(ctx: &Ctx) -> RunResult {
    let cands = ctx.all_digimons(Filter::opponent_digimon().max_level(4));
    Ok(
        match ctx
            .pick_from_iids_prompt(cands, 1, 1, &LINK_DELETE)?
            .first()
        {
            Some(t) => Outcome::Sequence(vec![Op::Delete { iid: t.clone() }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT21-074",
    name: "サテラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Black],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[Three Musketeers] in text: Cost 3.
        DigivolveReq {
            level: Some(4),
            in_text: Some(TextToken::ThreeMusketeers),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // Printed rainbow circle: any-color 超, cost 4. Form is a trait.
        DigivolveReq {
            traits: &["超"],
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::GPS],
    attribute: Attribute::Navi,
    form: Form::AppUltimate,
    link_dp: 4000,
    link: Some(LinkReq {
        min_level: None,
        traits: &["アプモン"],
        name: None,
        cost: 3,
        name_exact: None,
        in_text: None,
    }),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] By placing 1 [Appmon] or [Three Musketeers] trait card from your hand or trash as any of your Digimon's bottom digivolution card, until your opponent's turn ends, their effects can't return that Digimon to hands or decks or affect it with ＜De-Digivolve＞ effects.",
                "【登場時】【進化時】自分の手札/トラッシュから、特徴に「アプモン」/「三銃士」を持つカード1枚を自分のデジモンの進化元の下に置くことで、相手のターン終了まで、そのデジモンは相手の効果で手札/デッキに戻らず、≪退化≫の効果を受けない。",
                "【登場時】【進化時】從我方手牌/廢卡區中，將1張擁有「APP獸」/「三槍手」特徵的卡片放置在我方數碼寶貝的進化元下面，在對方回合結束前，該數碼寶貝不會因對方的效果而放回手牌/卡組、也不受《退化》的效果影響。",
                "【登场时】【进化时】可从我方的手牌/废弃区中，将1张拥有“应用兽”/“三枪手”特征的卡牌置于我方数码宝贝的进化源最下方，直到对方的回合结束为止，该数码宝贝不会因对方的效果而放回到手牌/卡组，且不受到《退化》效果的影响。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn]",
                "【進化時】【アタック時】[ターンに1回]",
                "【進化時】【攻擊時】［每回合1次］",
                "【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn] By trashing 1 card with the [Appmon] or [Three Musketeers] trait from your Digimon's digivolution cards, ＜De-Digivolve 1＞ 1 of your opponent's Digimon.",
                "【進化時】【アタック時】[ターンに1回]自分のデジモンの進化元から、特徴に「アプモン」/「三銃士」を持つカード1枚を破棄することで、相手のデジモン1体を≪退化1≫。",
                "【進化時】【攻擊時】［每回合1次］從我方數碼寶貝的進化元中，廢除1張擁有「APP獸」/「三槍手」特徵的卡片，並將對方1隻數碼寶貝《退化1》。",
                "【进化时】【攻击时】[每回合1次]可从我方数码宝贝的进化源中，丢弃1张拥有“应用兽”/“三枪手”特征的卡牌，并将对方的1只数码宝贝《退化1》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "link-1",
            registrations: &[3],
            section: EffectSection::Link,
            heading: Some(PromptText::new(
                "[When Linking]",
                "【リンク時】",
                "【連線時】",
                "【链接时】",
            )),
            text: PromptText::new(
                "[When Linking] Delete 1 of your opponent's level 4 or lower Digimon.",
                "【リンク時】Lv.4以下の相手のデジモン1体を消滅させる。",
                "【連線時】消滅對方1隻Lv.4以下的數碼寶貝。",
                "【链接时】消灭对方1只等级不高于Lv.4的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_OR_DIGIVOLVING_PLACE_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_OR_DIGIVOLVING_PLACE_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolvingOrAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1, // [Once Per Turn]
                condition: None,
                stages: &DIGIVOLVING_OR_ATTACKING_DEDIGIVOLVE_STAGES,
            },
        ),
        Effect::new(
            When::WhenLinking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Link,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_linking_delete(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static APPMON: CardDef = CardDef {
        number: "T-APP",
        name: "Appmonish",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::APPMON],
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_BASE: CardDef = CardDef {
        number: "T-OB",
        name: "OppBase",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_TOP: CardDef = CardDef {
        number: "T-OT",
        name: "OppTop",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.in_text == Some(TextToken::ThreeMusketeers) && r.cost == 3)
        );
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "dual-colour = OR lines"
        );
        assert!(
            crate::TextRef::test_family(crate::TextFamily::ThreeMusketeers).matches(&CARD),
            "074 whitelisted as [3M]-in-text"
        );
    }

    // [On Play]: place an [Appmon] card under a Digimon → it gains return/De-Digivolve immunity.
    #[test]
    fn on_play_place_then_grant_immunity() {
        let reg = Registry::new(vec![&CARD, &APPMON, &HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8; // play cost 7
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-HOST"])); // the protect target host
        g.players[0].hand = vec!["BT21-074".into(), "T-APP".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(
                    crate::card_test_choices::first_complete_selection(&e.decision().unwrap().kind),
                ),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(crate::card_test_choices::first_complete_selection(
                    &e.decision().unwrap().kind,
                )),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let mods = crate::collect_modifiers(c, &reg, 1);
        assert!(
            mods.contains(&Modifier::Immune(Immunity::ReturnByOpponentEffects)),
            "return immunity granted"
        );
        assert!(
            mods.contains(&Modifier::Immune(Immunity::DeDigivolveByOpponentEffects)),
            "De-Digivolve immunity granted"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .stack()
                .iter()
                .any(|x| x == "T-APP"),
            "[Appmon] placed under the host"
        );
    }

    // [When Digivolving] (effect[1], the PLACE box): place an [Appmon] card under a Digimon → it gains
    // return/De-Digivolve immunity (separate effect slot from [On Play]'s identical body).
    #[test]
    fn when_digivolving_place_then_grant_immunity() {
        static SRC4: CardDef = CardDef {
            number: "T-S4",
            name: "Src4mon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC4, &APPMON, &HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-S4"]));
        g.players[0].battle.push(inst(2, &["T-HOST"])); // the protect target host
        g.players[0].hand = vec!["BT21-074".into(), "T-APP".into()];
        g.players[0].deck = vec!["T-S4".into()]; // §8-1-3 digivolve draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(
                    crate::card_test_choices::first_complete_selection(&e.decision().unwrap().kind),
                ),
                DecisionKind::ChooseMaterials {
                    options, locations, ..
                } => {
                    let card = options
                        .iter()
                        .position(|card| card == "T-APP")
                        .expect("Appmon material");
                    let host = locations
                        .iter()
                        .position(|location| {
                            location.as_ref().is_some_and(|location| location.iid == 2)
                        })
                        .expect("protect target host");
                    e.answer_choice(Answer::Indices(vec![card, host]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(crate::card_test_choices::first_complete_selection(
                    &e.decision().unwrap().kind,
                )),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let mods = crate::collect_modifiers(c, &reg, 2);
        assert!(
            mods.contains(&Modifier::Immune(Immunity::ReturnByOpponentEffects)),
            "return immunity granted on digivolve"
        );
        assert!(
            mods.contains(&Modifier::Immune(Immunity::DeDigivolveByOpponentEffects)),
            "De-Digivolve immunity granted on digivolve"
        );
    }

    // Both immunities are SCOPED: after the real [On Play] grant, your OWN bounce and OWN
    // ＜De-Digivolve＞ still apply to the protected host; with the buffs live, the OPPONENT's
    // bounce and ＜De-Digivolve＞ are blocked. Revert the grants to the unscoped variants → the
    // own-side half fails; disable the scoped arms in `Sim::immune_to_return` /
    // `Sim::immune_to_dedigivolve` → the opponent half fails.
    #[test]
    fn immunities_scoped_to_opponent_effects_only() {
        // p0 [Main]: ＜De-Digivolve 1＞ iid 1 then bounce it (OWN-side processing).
        static OWN_DRIVER: CardDef = CardDef {
            number: "T-OWND",
            name: "Owndrivermon",
            card_type: CardType::Tamer,
            colors: &[Color::Purple],
            play_cost: CardNumber::new(2),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::DeDigivolve {
                                iid: ctx.game.test_reference(1),
                                max: 1,
                            },
                            crate::OpData::ReturnToHand {
                                iid: ctx.game.test_reference(1),
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        // p1 [Main]: the same two ops from the OPPONENT's side.
        static OPP_DRIVER: CardDef = CardDef {
            number: "T-OPPD",
            name: "Oppdrivermon",
            card_type: CardType::Tamer,
            colors: &[Color::Red],
            play_cost: CardNumber::new(2),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::DeDigivolve {
                                iid: ctx.game.test_reference(1),
                                max: 1,
                            },
                            crate::OpData::ReturnToHand {
                                iid: ctx.game.test_reference(1),
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        static UNDER4: CardDef = CardDef {
            number: "T-U4",
            name: "Under4mon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![
            &CARD,
            &APPMON,
            &HOST,
            &UNDER4,
            &OWN_DRIVER,
            &OPP_DRIVER,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        // The host has an under-card so an own ＜De-Digivolve 1＞ has something to trash.
        g.players[0].battle.push(inst(1, &["T-U4", "T-HOST"]));
        g.players[0].battle.push(inst(2, &["T-OWND"]));
        g.players[0].hand = vec!["BT21-074".into(), "T-APP".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(
                    crate::card_test_choices::first_complete_selection(&e.decision().unwrap().kind),
                ),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(crate::card_test_choices::first_complete_selection(
                    &e.decision().unwrap().kind,
                )),
            };
        }
        assert!(
            crate::collect_modifiers(e.committed(), &reg, 1)
                .contains(&Modifier::Immune(Immunity::ReturnByOpponentEffects)),
            "precondition: the protection is live"
        );
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(crate::card_test_choices::first_complete_selection(
                &e.decision().unwrap().kind,
            ));
        }
        let c = e.committed();
        // Own ＜De-Digivolve 1＞ trashed the placed [Appmon] + the host top... the top after the
        // place is T-HOST with T-U4 and T-APP under; De-Digivolve trashes from the TOP, so T-HOST
        // goes and the own bounce then returns the new top. Assert the host stack left the field.
        assert!(
            c.players[0].battle.iter().all(|i| i.iid != 1),
            "your OWN ＜De-Digivolve＞ + bounce still process the protected host"
        );
        // Opponent side: fresh board, scoped buffs live; THEIR ops are both blocked.
        let mut g2 = Game::new();
        g2.turn = 1;
        g2.phase = Phase::Main;
        g2.turn_count = 6;
        g2.memory = -5;
        g2.next_iid = 40;
        let mut host2 = inst(1, &["T-U4", "T-HOST"]);
        host2.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::ReturnByOpponentEffects),
            crate::DurationData::UntilNextTurn,
        ));
        host2.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DeDigivolveByOpponentEffects),
            crate::DurationData::UntilNextTurn,
        ));
        g2.players[0].battle.push(host2);
        g2.players[1].battle.push(inst(10, &["T-OPPD"]));
        let mut e2 = Engine::new(g2, &reg);
        let mut r2 = e2.act(Action::ActivateMain { iid: 10 });
        let mut guard = 0;
        while r2 == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r2 = e2.answer_choice(crate::card_test_choices::first_complete_selection(
                &e2.decision().unwrap().kind,
            ));
        }
        let c2 = e2.committed();
        let host_after = c2.players[0].battle.iter().find(|i| i.iid == 1);
        assert!(
            host_after.is_some_and(|i| i.stack() == ["T-U4", "T-HOST"]),
            "the OPPONENT's ＜De-Digivolve＞ and bounce are both blocked"
        );
    }

    // §15-7-5: with no opponent Digimon to ＜De-Digivolve＞, the trash gate is still offered and
    // saying yes really trashes the [Appmon] under-card.
    #[test]
    fn the_dedigivolve_gate_is_offered_with_no_opponent_digimon() {
        static SRC4B: CardDef = CardDef {
            number: "T-S4B",
            name: "Src4bmon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC4B, &APPMON, &HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        // An [Appmon] under-card on another friendly Digimon pays the cost; p1's board is empty.
        g.players[0].battle.push(inst(1, &["T-S4B"]));
        g.players[0].battle.push(inst(2, &["T-APP", "T-HOST"]));
        g.players[0].hand = vec!["BT21-074".into()];
        g.players[0].deck = vec!["T-S4B".into()]; // §8-1-3 digivolve draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if matches!(d.kind, DecisionKind::Optional { .. }) {
                if d.prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(DEDIGIV_GATE.text())
                {
                    saw_gate = true;
                } else {
                    r = e.answer_choice(Answer::Bool(false));
                    continue;
                }
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&DEDIGIV_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                        e.answer_choice(Answer::Bool(true))
                    } else {
                        e.answer_choice(Answer::Bool(false)) // decline the place box
                    }
                }
                _ => e.answer_choice(Answer::Indices(vec![0])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            saw_gate,
            "the ＜De-Digivolve＞ trash gate was offered with an empty benefit"
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .map(|i| i.stack().to_vec()),
            Some(vec!["T-HOST".to_string()]),
            "the cost was really paid (the [Appmon] under-card was trashed)"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was paid, so no processing-condition-unmet"
        );
    }

    #[test]
    fn when_linking_deletes_le_level4() {
        static HOST74: CardDef = CardDef {
            number: "T-H74",
            name: "Host74mon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            traits: &[crate::TypeTrait::APPMON],
            ..CardDef::EMPTY
        };
        static OPP_L5: CardDef = CardDef {
            number: "T-OL5",
            name: "OppL5",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST74, &OPP_BASE, &OPP_L5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-H74"])); // an [Appmon] host
        g.players[0].hand = vec!["BT21-074".into()]; // Satellamon as a link card
        g.players[1].battle.push(inst(10, &["T-OB"])); // level 3 — deletable
        g.players[1].battle.push(inst(11, &["T-OL5"])); // level 5 — NOT deletable
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Link {
            player: 0,
            source: LinkSource::Hand(0),
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only the level-≤4 opponent is offered"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the level-≤4 opponent deleted when Satellamon got linked"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the level-5 opponent survives"
        );
    }

    // [When Digivolving]: trash an [Appmon] under-card from your Digimon → ＜De-Digivolve 1＞ an opponent.
    #[test]
    fn digivolving_trash_dv_then_dedigivolve() {
        let reg = Registry::new(vec![&CARD, &APPMON, &HOST, &OPP_BASE, &OPP_TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        // A source with an [Appmon] under-card (the trash-cost) so Satellamon can digivolve onto it.
        g.players[0].battle.push(inst(1, &["T-APP", "T-HOST"])); // Lv.4 top w/ Appmon under
        g.players[0].hand = vec!["BT21-074".into()];
        g.players[0].deck = vec!["T-OB".into()];
        g.players[1].battle.push(inst(10, &["T-OB", "T-OT"])); // Lv.4 over Lv.3 → De-Digivolve 1
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // effect[0] place gate — decline (no [Appmon] in hand/trash to place anyway).
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // The opponent was ＜De-Digivolve 1＞'d to its base (the Appmon under-card paid the cost).
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .stack()
                .len(),
            1,
            "opponent ＜De-Digivolve 1＞'d"
        );
    }
}
