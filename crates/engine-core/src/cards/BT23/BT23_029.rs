//! BT23-029 Antylamon（アンティラモン） — Digimon / Yellow·Green / Lv.5 / DP 7000 / play 7 / Ultimate / Data /
//!   [Holy Beast]/[Deva]/[CS].
//! Digivolve: Yellow/Green Lv.4: Cost 4 (§4-24 two single-colour OR lines).
//!   [Special Digivolution Condition] [Digivolve] [Turuiemon]/[Wendigomon]/Lv.4 w/[CS] trait: Cost 3.
//! [Effect]
//!   ＜Alliance＞
//!   [All Turns] [Once Per Turn] When any of your cards with the [Beast], [Beastkin] or [CS] trait
//!     are played, until your opponent's turn ends, 1 of their Digimon can't activate
//!     [When Digivolving] effects.
//! [Inherited]
//!   [All Turns] [Once Per Turn] When any of your other Digimon suspend, 1 of your opponent's
//!     Digimon gets -4000 DP for the turn.
//! [Security] (none)
//!
//! References: Q5265, Q5266-Q5270, §15-14-1.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_029::DEBUFF_PICK;
use crate::decision::prompt::catalog::bt23_029::RESTRICT_PICK;

/// Whether the played card's top def carries the [Beast]/[Beastkin]/[CS] trait.
fn beast_beastkin_or_cs(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt23_029::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt23_029::TRAIT_EXACT_2.matches(&d)
        || crate::card_query::catalog::bt23_029::TRAIT_EXACT_3.matches(&d)
}

/// `[All Turns][OPT]`: when any of YOUR [Beast]/[Beastkin]/[CS] cards are played (Digimon or
/// Tamer), 1 opponent Digimon can't activate `[When Digivolving]` effects until their turn ends.
fn on_your_trait_card_played_trigger(ctx: &Ctx) -> bool {
    ctx.event.plays().iter().any(|play| {
        play.player == ctx.controller
            && top_card_def(ctx.game, ctx.registry, play.iid.clone())
                .is_some_and(|d| beast_beastkin_or_cs(&d))
    })
}

fn on_your_trait_card_played(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &RESTRICT_PICK)? {
            Some(t) => Outcome::Sequence(vec![Op::Restrict {
                iid: t,
                restriction: Restriction::WhenDigivolvingEffects,
                duration: until_their_turn_end(ctx),
            }]),
            None => Outcome::Nothing,
        },
    )
}

/// Inherited `[All Turns][OPT]`: when any of your OTHER Digimon suspend, 1 opponent Digimon
/// -4000 DP for the turn.
fn inherited_on_other_suspend(ctx: &Ctx) -> RunResult {
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|m| {
        m.owner == ctx.controller
            && m.facts.is_digimon
            && Some(m.iid.clone()) != ctx.self_iid.clone()
    }) {
        return Ok(Outcome::Nothing);
    }
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)? {
            Some(t) => Outcome::Sequence(vec![Op::ModifyDp {
                iid: t,
                delta: -4000,
                duration: Duration::ThisTurn,
            }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT23-029",
    name: "アンティラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Green],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Turuiemon]/[Wendigomon]/Lv.4 w/[CS] trait: Cost 3.
        DigivolveReq {
            name_exact: Some("トゥルイエモン"),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("ウェンディモン"),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::HOLY_BEAST,
        crate::TypeTrait::DEVA,
        crate::TypeTrait::CS,
    ],
    properties: &[Property::Alliance],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When any of your cards with the [Beast], [Beastkin] or [CS] trait are played, until your opponent's turn ends, 1 of their Digimon can't activate [When Digivolving] effects.",
                "【お互いのターン】[ターンに1回]特徴に「獣型」/「獣人型」/「CS」を持つ自分のカードが登場したとき、相手のターン終了まで、相手のデジモン1体の【進化時】効果は発揮しない。",
                "【雙方回合】［每回合1次］我方擁有「獸型」/「獸人型」/「CS」特徵的卡片登場時，在對方回合結束前，對方1隻數碼寶貝不會發揮【進化時】效果。",
                "【双方的回合】[每回合1次]当我方拥有“兽型”/“兽人型”/“CS”特征的卡牌登场时，直到对方的回合结束为止，对方的1只数码宝贝不发动【进化时】效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When any of your other Digimon suspend, 1 of your opponent's Digimon gets -4000 DP for the turn.",
                "【お互いのターン】[ターンに1回]他の自分のデジモンがレストしたとき、ターン終了まで、相手のデジモン1体をDP-4000。",
                "【雙方回合】［每回合1次］我方其他數碼寶貝休息時，在回合結束前，對方1隻數碼寶貝的DP值-4000。",
                "【双方的回合】[每回合1次]当我方的其它数码宝贝转换为休息状态时，直到回合结束为止，对方1只数码宝贝的DP-4000。",
            ),
        },
    ],
    effects: {
        static BOX_0: EffectBox = EffectBox {
            turn: TurnScope::Always,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: Some(EffectCondition::AtTrigger(
                on_your_trait_card_played_trigger,
            )),
            run: |ctx| on_your_trait_card_played(ctx),
        };
        &[
            BOX_0.at(When::WhenPlayed),
            BOX_0.at(When::WhenTamerPlayed),
            Effect::new(
                When::WhenSuspended,
                EffectBox {
                    turn: TurnScope::Always,
                    active_at: EffectLocation::Inherited,
                    uses_per_turn: 1,
                    condition: None,
                    run: |ctx| inherited_on_other_suspend(ctx),
                },
            ),
        ]
    },
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TOP5: CardDef = CardDef {
        number: "T-TOP5",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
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

    #[test]
    fn data_lines() {
        assert!(CARD.properties.contains(&Property::Alliance));
        assert_eq!(CARD.digivolve.len(), 5);
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "dual-colour = OR lines"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("トゥルイエモン") && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("ウェンディモン") && r.cost == 3)
        );
    }

    // Q5265: playing this card itself (it has [CS]) fires its own [All Turns] box → the picked
    // opponent Digimon can't activate [When Digivolving] effects.
    #[test]
    fn triggers_on_its_own_play_and_restricts() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT23-029".into()];
        g.players[1].battle.push(inst(20, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![20])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 1, "play cost 7 paid (8 → 1)");
        let mods = crate::collect_modifiers(c, &reg, 20);
        assert!(
            mods.contains(&Modifier::Restrict(Restriction::WhenDigivolvingEffects)),
            "the picked Digimon can't activate [When Digivolving] effects (Q5265: self-play fires it)"
        );
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 20)
            .expect("opp");
        assert!(
            opp.buffs()
                .iter()
                .any(|b| matches!(b.duration, crate::DurationData::UntilNextTurn)),
            "fired on your turn → until the OPPONENT's turn ends"
        );
    }

    // effect[1] `[When Tamer Played]`: playing a [CS]-trait Tamer fires the same restriction box.
    #[test]
    fn tamer_play_restricts_when_digivolving() {
        static CS_TAMER: CardDef = CardDef {
            number: "T-CST",
            name: "CSTamer",
            card_type: CardType::Tamer,
            colors: &[Color::Yellow],
            play_cost: CardNumber::new(2),
            traits: &[crate::TypeTrait::CS],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &CS_TAMER, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT23-029"]));
        g.players[0].hand = vec!["T-CST".into()];
        g.players[1].battle.push(inst(20, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![20])), StepResult::Idle);
        let mods = crate::collect_modifiers(e.committed(), &reg, 20);
        assert!(
            mods.contains(&Modifier::Restrict(Restriction::WhenDigivolvingEffects)),
            "playing the [CS] Tamer restricted the picked opponent Digimon"
        );
    }

    // A played card WITHOUT the [Beast]/[Beastkin]/[CS] trait does not fire the box.
    #[test]
    fn no_trigger_for_a_traitless_play() {
        let reg = Registry::new(vec![&CARD, &TOP5, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT23-029"]));
        g.players[0].hand = vec!["T-TOP5".into()];
        g.players[1].battle.push(inst(20, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle,
            "no trait → no trigger, no decision"
        );
        let mods = crate::collect_modifiers(e.committed(), &reg, 20);
        assert!(!mods.contains(&Modifier::Restrict(Restriction::WhenDigivolvingEffects)));
    }

    // Inherited: another own Digimon suspends (attack declaration) → 1 opponent Digimon -4000.
    #[test]
    fn inherited_debuffs_when_other_digimon_suspends() {
        let reg = Registry::new(vec![&CARD, &TOP5, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 40;
        // Antylamon buried under a Lv.5 top → only its inherited box is live.
        g.players[0].battle.push(inst(1, &["BT23-029", "T-TOP5"]));
        g.players[0].battle.push(inst(2, &["T-TOP5"])); // the attacker (another own Digimon)
        g.players[1].battle.push(inst(20, &["T-OPP"]));
        g.players[1].security = vec!["T-OPP".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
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
        assert_eq!(
            crate::effective_dp(c, &reg, 20),
            9000 - 4000,
            "the attack-declaration suspend fired the inherited -4000"
        );
    }
}
