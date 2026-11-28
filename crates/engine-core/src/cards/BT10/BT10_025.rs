//! BT10-025 Cyberdramon（サイバードラモン） — Blue Digimon, Lv.5, DP 7000, play cost 8, Ultimate, Vaccine,
//! [Alien Humanoid]/[Blue Flare].
//! Digivolve: Blue Lv.4: Cost 3.
//! Effect: [Hand][Main] If you have a Digimon with [Blue Flare] in its traits in play, by paying 3
//!         memory, place this card under 1 of those Digimon as its bottom digivolution card. Then,
//!         unsuspend that Digimon.
//! Inherited: [All Turns] While your opponent has 2 or more Digimon in play, this Digimon gets +1000 DP.
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt10_025::PLACE_GATE;
use crate::decision::prompt::catalog::bt10_025::PLACE_HOST;

fn has_blue_flare(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt10_025::TRAIT_EXACT_1.matches(&d)
}

/// The controller's battle-area Digimon whose current TOP card has [Blue Flare] in its traits.
fn blue_flare_hosts(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| has_blue_flare(&d)))
        .collect()
}

/// §15-8-4: the `[Hand][Main]` is only offered when a [Blue Flare]-trait host is in play.
fn has_blue_flare_host(ctx: &Ctx) -> bool {
    !blue_flare_hosts(ctx).is_empty()
}

const HAND_MAIN_PLACE_SELF_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if blue_flare_hosts(ctx).is_empty() {
            return false;
        }
        let Some(_) = ctx.activating_hand_idx() else {
            return false;
        };
        // §15-7 "by paying 3 memory" — labeled yes/no gate, then the host pick.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PLACE_GATE),
        payment: CostPlan::One(CostPart::PayMemory { amount: 3 }),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(hand_index) = ctx.activating_hand_idx() else {
                return Ok(Outcome::Nothing);
            };

            // §15-8-3-7: the hosts are read on the board the memory payment left.
            let hosts = blue_flare_hosts(ctx);
            let Some(host) = ctx
                .pick_from_iids_prompt(hosts, 1, 1, &PLACE_HOST)?
                .first()
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![
                Op::PlaceHandCardUnderAsDigivolution {
                    host: host.clone(),
                    hand_index,
                    bottom: true,
                },
                Op::Unsuspend { iid: host },
            ]))
        }),
    }),
};

fn inherited_opp_two_dp_condition(pctx: &PersistentCtx) -> bool {
    let opp = 1 - pctx.controller;
    let count = pctx
        .game
        .battle(opp)
        .filter(|i| top_card_def(pctx.game, pctx.registry, i.iid()).is_some_and(|d| d.is_digimon()))
        .count();
    count >= 2
}

pub static CARD: CardDef = CardDef {
    number: "BT10-025",
    name: "サイバードラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[
        crate::TypeTrait::ALIEN_HUMANOID,
        crate::TypeTrait::BLUE_FLARE,
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Hand][Main]",
            "[手札]【メイン】",
            "[手牌]【主要】",
            "[手牌]【主要】",
        )),
        text: PromptText::new(
            "[Hand][Main] If you have a Digimon with [Blue Flare] in its traits in play, by paying 3 memory, place this card under 1 of those Digimon as its bottom digivolution card. Then, unsuspend that Digimon.",
            "[手札]【メイン】特徴に「ブルーフレア」を持つ自分のデジモンがいるとき、3コスト支払うことで、このカードをそのデジモン1体の進化元の下に置く。その後、そのデジモンをアクティブにする。",
            "[手牌]【主要】場上存在我方擁有「Blue Flare」特徵的數碼寶貝時，耗費3消耗值，並將這張卡片放置在該數碼寶貝的進化元下面。之後，該數碼寶貝置為活動狀態。",
            "[手牌]【主要】当我方场上存在拥有“蓝色闪耀”特征的数码宝贝时，可支付3费用，并将此卡牌置于其中1只数码宝贝的进化源最下方。此后，将该数码宝贝转换为活跃状态。",
        ),
    }],
    effects: &[Effect::staged_option_use(StagedProgram {
        turn: TurnScope::Unmarked,
        uses_per_turn: 0,
        condition: Some(EffectCondition::AtActivation(has_blue_flare_host)),
        stages: &HAND_MAIN_PLACE_SELF_STAGES,
    })],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: inherited_opp_two_dp_condition,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::legal_actions;

    static BF_HOST: CardDef = CardDef {
        number: "T-BFH",
        name: "BlueFlareHost",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::BLUE_FLARE],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PL",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static BLUE4: CardDef = CardDef {
        number: "T-B4",
        name: "Blue4",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Hand][Main]: with a [Blue Flare] host, place Cyberdramon under it (bottom), pay 3, unsuspend it.
    #[test]
    fn hand_main_places_under_blue_flare_host() {
        let reg = Registry::new(vec![&CARD, &BF_HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 30;
        let mut host = inst(1, &["T-BFH"]);
        host.suspended = true; // will be unsuspended by the effect
        g.players[0].battle.push(host);
        g.players[0].hand = vec!["BT10-025".into()];
        assert!(
            legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateHandMain {
                    player: 0,
                    hand_idx: 0
                }),
            "[Hand][Main] legal with a [Blue Flare] host"
        );
        let start = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateHandMain {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host on field");
        assert_eq!(
            host.stack_bottom().map(String::as_str),
            Some("BT10-025"),
            "buried as the bottom dv card"
        );
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("T-BFH"),
            "host top unchanged"
        );
        assert!(!host.suspended, "the host was unsuspended");
        assert!(
            !c.players[0].hand.iter().any(|x| x == "BT10-025"),
            "left the hand"
        );
        assert_eq!(start - crate::memory_from(c, 0), 3, "paid 3 memory");
    }

    // [Hand][Main]: NOT legal without a [Blue Flare]-trait Digimon in play.
    #[test]
    fn hand_main_not_legal_without_blue_flare_host() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-PL"])); // not a [Blue Flare] Digimon
        g.players[0].hand = vec!["BT10-025".into()];
        assert!(
            !legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateHandMain {
                    player: 0,
                    hand_idx: 0
                }),
            "[Hand][Main] not legal without a [Blue Flare] host"
        );
    }

    // inherited +1000 DP while the opponent has 2+ Digimon.
    #[test]
    fn inherited_plus_1000_while_opp_has_two() {
        let reg = Registry::new(vec![&CARD, &OPP, &BLUE4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.players[0].battle.push(inst(1, &["BT10-025", "T-B4"]));
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        g.players[1].battle.push(inst(11, &["T-OPP"]));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 5000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            5000,
            "B4 4000 + inherited 1000"
        );
        g.players[1].battle.pop();
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 4000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            4000,
            "no bonus when opp has only 1"
        );
    }
}
