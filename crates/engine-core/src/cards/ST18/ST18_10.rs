//! ST18-10 GrandGalemon（グランゲイルモン） — Green Digimon, Lv.5, DP 7000, play cost 7, Ultimate,
//! [Bird Dragon][Vortex Warriors][LIBERATOR], Data.
//! Digivolve: Green Lv.4: Cost 3.
//! Effect: [On Play] [When Digivolving] Suspend 1 Digimon. If this effect suspended your Digimon,
//!         you may play 1 Digimon card with [Avian] or [Bird] in any of its traits and 3000 DP or
//!         less from your hand without paying the cost.
//! Inherited: [Your Turn] [Once Per Turn] When this Digimon attacks your opponent's Digimon, this
//!            Digimon may unsuspend.
//! Security: (none)
//!
//! References: §1-3-3, §15-15-5.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st18_10::SUSPEND_PROMPT;

use crate::decision::prompt::catalog::st18_10::UNSUSPEND_PROMPT;

/// 「特徴に「鳥」を含むDP3000以下のデジモンカード」.
fn avian_or_bird_le3000(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.is_dp_at_most(3000)
        && crate::card_query::catalog::st18_10::TRAIT_CONTAINS_1.matches(&d)
}

fn suspend_then_maybe_play(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::any_digimon(), false, &SUSPEND_PROMPT)?
    else {
        return Ok(Outcome::Nothing);
    };
    // "If this effect suspended YOUR Digimon": the side is read here (§1-3-3 shared gate), the
    // suspend itself is read from the applied report on the post-op board.
    let yours = effect_suspends_your_digimon(ctx, target.clone());
    Ok(Outcome::then_sequence(
        vec![Op::Suspend { iid: target }],
        move |ctx, applied| {
            if !yours || !applied.took_effect(0) {
                return Ok(Outcome::Nothing);
            }
            play_one_card_from_zones_step(ctx, &[Zone::Hand], avian_or_bird_le3000)
        },
    ))
}

fn inherited_may_unsuspend(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "When this Digimon attacks your opponent's Digimon" — only a Digimon target counts.
    let Event::Attacking {
        target: AttackTarget::Digimon(_),
        ..
    } = &ctx.event
    else {
        return Ok(Outcome::Nothing);
    };
    if !ctx.activation_gate(&UNSUSPEND_PROMPT)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
}

pub static CARD: CardDef = CardDef {
    number: "ST18-10",
    name: "グランゲイルモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(4),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[
        crate::TypeTrait::BIRD_DRAGON,
        crate::TypeTrait::VORTEX_WARRIORS,
        crate::TypeTrait::LIBERATOR,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play][When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play][When Digivolving] Suspend 1 Digimon. If this effect suspended your Digimon, you may play 1 Digimon card with [Avian] or [Bird] in any of its traits and 3000 DP or less from your hand without paying the cost.",
                "【登場時】【進化時】デジモン1体をレストさせる。この効果で自分のデジモンがレストしたなら、自分の手札から、特徴に「鳥」を含むDP3000以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【登場時】【進化時】使1隻數碼寶貝休息。若我方數碼寶貝因此效果休息，從我方手牌中，1張含有「鳥」特徵DP值3000以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【登场时】【进化时】将1只数码宝贝转换为休息状态。若我方的数码宝贝因此效果转换为休息状态，则可以从我方的手牌中，不支付费用登场1张特征中包含“鸟”且DP不高于3000的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When this Digimon attacks your opponent's Digimon, this Digimon may unsuspend.",
                "【自分のターン】[ターンに1回]このデジモンが相手のデジモンにアタックしたとき、このデジモンをアクティブにできる。",
                "【我方回合】［每回合1次］此數碼寶貝攻擊對方的數碼寶貝時，此數碼寶貝可置為活動狀態。",
                "【我方的回合】[每回合1次]当此数码宝贝攻击对方的数码宝贝时，可以将此数码宝贝转换为活跃状态。",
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
                run: |ctx| suspend_then_maybe_play(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| suspend_then_maybe_play(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_may_unsuspend(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MINE: CardDef = CardDef {
        number: "T-MINE",
        name: "Minemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SMALL_BIRD: CardDef = CardDef {
        number: "T-BIRD",
        name: "Birdmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::BIRD],
        ..CardDef::EMPTY
    };
    // A Green Lv.4 base to digivolve GrandGalemon from.
    static G4: CardDef = CardDef {
        number: "T-G4",
        name: "Green4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A Lv.6 top so GrandGalemon's INHERITED box is live (buried under-card).
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Box coverage: effect[1] `[When Digivolving]` — the same suspend-then-maybe-play body
    // on the digivolve trigger.
    #[test]
    fn when_digivolving_suspend_then_free_play() {
        let reg = Registry::new(vec![&CARD, &MINE, &SMALL_BIRD, &G4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-G4"])); // the digivolve target
        g.players[0].battle.push(inst(2, &["T-MINE"])); // your unsuspended Digimon
        g.players[0].hand = vec!["ST18-10".into(), "T-BIRD".into()];
        g.players[0].deck = vec!["T-G4".into(); 2]; // §8-1-3 digivolve draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Iids(vec![2]),    // suspend YOUR Digimon
                Answer::Bool(true),       // yes, take the conditional free play
                Answer::Indices(vec![0]), // the ≤3000 DP [Bird] in hand
            ],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.suspended),
            "your Digimon was suspended by the effect"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-BIRD")),
            "the [Bird] Digimon was played for free"
        );
    }

    // Box coverage: effect[2], the inherited `[Your Turn][OPT]` — attacking an opponent's
    // Digimon lets the carrier unsuspend (it just suspended to declare the attack).
    #[test]
    fn inherited_may_unsuspend_when_attacking_a_digimon() {
        let reg = Registry::new(vec![&CARD, &MINE, &TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["ST18-10", "T-TOP"])); // buried → inherited box live
        let mut foe = inst(10, &["T-MINE"]);
        foe.suspended = true; // §11-2-6
        g.players[1].battle.push(foe);
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            },
            &[Answer::Bool(true)], // yes, unsuspend
        );
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "the carrier unsuspended after declaring the attack"
        );
    }

    // §B-2: your only other Digimon CAN'T be suspended (`Restriction::Suspend`). It is
    // still the chosen target, the suspend op does nothing, and "if this effect suspended your
    // Digimon" is read from the applied report ⇒ no free play is offered.
    #[test]
    fn a_suspend_that_did_not_happen_offers_no_free_play() {
        static NO_SUSPEND: CardDef = CardDef {
            number: "T-NOSUS",
            name: "Nosusmon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(3),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| {
                    vec![Modifier::Restrict(Restriction::Suspend)]
                }),
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &NO_SUSPEND, &SMALL_BIRD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 10;
        g.players[0].hand = vec!["ST18-10".into(), "T-BIRD".into()];
        g.players[0].battle = vec![inst(2, &["T-NOSUS"])]; // yours, but it can't be suspended
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut offered_free_play = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            if crate::card_test_choices::has_offered_selection(&e) {
                offered_free_play = true;
            }
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    offered_free_play = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => {
                    offered_free_play = true;
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            !offered_free_play,
            "nothing was suspended by this effect ⇒ the free play is never offered"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| !i.suspended),
            "the restricted Digimon stayed unsuspended"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-BIRD".to_string()),
            "the [Bird] stayed in hand"
        );
    }

    // Play GrandGalemon, suspend YOUR own Digimon → the conditional play-from-hand becomes available.
    #[test]
    fn suspending_your_digimon_enables_the_free_play() {
        let reg = Registry::new(vec![&CARD, &MINE, &SMALL_BIRD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 10;
        g.players[0].hand = vec!["ST18-10".into(), "T-BIRD".into()];
        g.players[0].battle = vec![inst(2, &["T-MINE"])]; // your unsuspended Digimon
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut played_bird = false;
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2])) // suspend YOUR Digimon
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // gate: yes, play the bird
                DecisionKind::ChooseCards { .. } => {
                    played_bird = true;
                    e.answer_choice(Answer::Indices(vec![0])) // play the small bird
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            played_bird,
            "the conditional play should be offered after suspending your Digimon"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .suspended
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(|s| s.as_str()) == Some("T-BIRD"))
        );
    }

    // box #1 [When Digivolving] (real drive): the same body off the printed Green Lv.4 cost-3 line.
    #[test]
    fn when_digivolving_suspending_your_digimon_enables_the_free_play() {
        // A Green Lv.4 digivolve source.
        static SRC4: CardDef = CardDef {
            number: "T-SRC4",
            name: "Src4mon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &MINE, &SMALL_BIRD, &SRC4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 10;
        g.players[0].battle = vec![
            inst(1, &["T-SRC4"]), // the digivolve source
            inst(2, &["T-MINE"]), // your unsuspended Digimon (the suspend target)
        ];
        g.players[0].hand = vec!["ST18-10".into(), "T-BIRD".into()];
        g.players[0].deck = vec!["T-SRC4".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Iids(vec![2]),    // suspend YOUR Digimon
                Answer::Bool(true),       // the conditional play gate
                Answer::Indices(vec![0]), // play the ≤3000 DP [Bird]
            ],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.suspended),
            "[When Digivolving] suspended your own Digimon"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-BIRD")),
            "which opened the free [Bird] play"
        );
        assert_eq!(c.memory, 10 - 3, "only the digivolve cost 3 was paid");
    }

    // box #2 inherited [Your Turn][OPT] (real drive): GrandGalemon sits UNDER the attacking top, and
    // the attack targets an opponent DIGIMON → the host may unsuspend after declaring.
    #[test]
    fn inherited_attack_on_a_digimon_may_unsuspend_the_host() {
        // A weak defender, so the attacker SURVIVES the battle and its unsuspend is observable.
        static WEAK: CardDef = CardDef {
            number: "T-WEAK",
            name: "Weakmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(3),
            dp: CardNumber::new(1000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &MINE, &SMALL_BIRD, &WEAK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 10;
        // GrandGalemon is the DIGIVOLUTION card; T-MINE is the active top.
        let mut host = inst(1, &["ST18-10", "T-MINE"]);
        host.entered_turn = 1; // not summoning-sick
        g.players[0].battle.push(host);
        let mut defender = inst(2, &["T-WEAK"]);
        defender.suspended = true; // a suspended Digimon is a legal attack target
        g.players[1].battle.push(defender);
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(2),
            },
            &[Answer::Bool(true)], // accept the "may unsuspend"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "the inherited box unsuspended the attacker after it declared"
        );
    }
}
