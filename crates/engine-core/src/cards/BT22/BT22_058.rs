//! BT22-058 Dreammon（ドリーモン） — Digimon / Black / Lv.4 / DP 4000 / play 4 / Sup./Appmon / Entertainment /
//!   [Dream].
//! Digivolve: 黒 Lv.3から2; 全 並から2 (rainbow circle; no color restriction).
//! [Effect]
//!   [All Turns] [Once Per Turn] When this Digimon gets linked, your opponent's effects can't return 1
//!     of your Digimon to hands or decks until their turn ends.
//! [Link DP] +3000 DP
//! [Link Condition] ＜Link＞ [Appmon] trait: Cost 2
//! [Link Effect] [When Linking] ＜De-Digivolve 1＞ 1 of your opponent's Digimon.
//! [Inherited] (none)
//! [Security] (none)
//!
//! References: §2-6.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_058::DEDIG_PICK;
use crate::decision::prompt::catalog::bt22_058::PROTECT_PICK;

/// effect[0] `[All Turns][OPT]` `When::AnyLinked`: when Dreammon gets linked, protect 1 of your
/// Digimon from being returned to hand/deck by (the opponent's) effects until their turn ends.
fn on_linked_protect(ctx: &Ctx) -> RunResult {
    let Event::Linked { ref members } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !members
        .iter()
        .any(|m| Some(m.host.clone()) == ctx.self_iid.clone())
    {
        return Ok(Outcome::Nothing);
    }
    match ctx.pick_digimon_prompt(Filter::your_digimon(), false, &PROTECT_PICK)? {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::GrantImmunity {
            targets: vec![iid],
            immunity: Immunity::ReturnByOpponentEffects,
            duration: until_their_turn_end(ctx),
        }])),
        None => Ok(Outcome::Nothing),
    }
}

/// effect[1] inherited `[When Linking]`: ＜De-Digivolve 1＞ 1 opponent Digimon.
fn on_linking_dedigivolve(ctx: &Ctx) -> RunResult {
    match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIG_PICK)? {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::DeDigivolve { iid, max: 1 }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT22-058",
    name: "ドリーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // Printed rainbow circle: any-color 並, cost 2. Form is a trait.
        DigivolveReq {
            traits: &["並"],
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DREAM],
    attribute: Attribute::Entertainment,
    form: Form::AppSuper,
    link: Some(LinkReq {
        min_level: None,
        traits: &["アプモン"],
        name: None,
        cost: 2,
        name_exact: None,
        in_text: None,
    }),
    link_dp: 3000,
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon gets linked, your opponent's effects can't return 1 of your Digimon to hands or decks until their turn ends.",
                "【お互いのターン】[ターンに1回]このデジモンがリンクしたとき、相手のターン終了まで、自分のデジモン1体は相手の効果で手札/デッキに戻らない。",
                "【雙方回合】［每回合1次］此數碼寶貝連線時，在對方回合結束前，我方1隻數碼寶貝不會因對方的效果而放回手牌/卡組。",
                "【双方的回合】[每回合1次]当此数码宝贝进行链接时，直到对方的回合结束为止，我方的1只数码宝贝不会因对方的效果而放回到手牌/卡组。",
            ),
        },
        EffectText {
            passive: &[],
            id: "link-1",
            registrations: &[1],
            section: EffectSection::Link,
            heading: Some(PromptText::new(
                "[When Linking]",
                "【リンク時】",
                "【連線時】",
                "【链接时】",
            )),
            text: PromptText::new(
                "[When Linking] ＜De-Digivolve 1＞ 1 of your opponent's Digimon.",
                "【リンク時】相手のデジモン1体を≪退化1≫。",
                "【連線時】將對方1隻數碼寶貝《退化1》。",
                "【链接时】将对方的1只数码宝贝《退化1》。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::AnyLinked,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_linked_protect(ctx),
            },
        ),
        Effect::new(
            When::WhenLinking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Link,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_linking_dedigivolve(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A carrier whose [Appmon] trait satisfies the link card's ＜Link＞ [Appmon] condition (Dreammon
    // itself is the host here — plugged INTO by a separate link card).
    static LINKER: CardDef = CardDef {
        number: "T-LNK",
        name: "Linkermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::APPMON],
        link: Some(LinkReq {
            min_level: None,
            traits: &["アプモン"],
            name: None,
            cost: 0,
            name_exact: None,
            in_text: None,
        }),
        link_dp: 1000,
        ..CardDef::EMPTY
    };
    // An [Appmon] host that Dreammon (as a link card) plugs into, plus a Lv.5 opponent to De-Digivolve.
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::APPMON],
        ..CardDef::EMPTY
    };
    static FOE5: CardDef = CardDef {
        number: "T-FOE5",
        name: "Foe5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static FOE4: CardDef = CardDef {
        number: "T-FOE4",
        name: "Foe4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [All Turns] AnyLinked: Dreammon (a battle Digimon = the host) gets a link card plugged into it →
    // protect 1 of your Digimon from return-by-effects.
    #[test]
    fn gets_linked_grants_return_immunity() {
        let reg = Registry::new(vec![&CARD, &LINKER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        // Dreammon (with the [Appmon] trait) is the carrier being linked INTO.
        g.players[0].battle.push(inst(1, &["BT22-058"]));
        g.players[0].hand = vec!["T-LNK".into()];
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
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            crate::collect_modifiers(c, &reg, 1)
                .contains(&Modifier::Immune(Immunity::ReturnByOpponentEffects)),
            "the chosen Digimon gained the opponent-scoped return immunity"
        );
    }

    // The immunity is SCOPED: after the real link-triggered grant, your OWN effect still returns
    // the protected Digimon; with the buff live, the OPPONENT's bounce is blocked. Revert the
    // grant to unscoped `ReturnByEffects` → the own-side half fails; disable the scoped arm in
    // `Sim::immune_to_return` → the opponent half fails.
    #[test]
    fn return_immunity_scoped_to_opponent_effects_only() {
        // p0 [Main]: return iid 1 (p0's OWN protected Dreammon) to hand.
        static OWN_BOUNCER: CardDef = CardDef {
            number: "T-OBNC",
            name: "Ownbouncemon",
            card_type: CardType::Tamer,
            colors: &[Color::Black],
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
                            crate::OpData::ReturnToHand {
                                iid: ctx.game.test_reference(1),
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        // p1 [Main]: return iid 1 (p0's protected Digimon) to hand.
        static OPP_BOUNCER: CardDef = CardDef {
            number: "T-PBNC",
            name: "Oppbouncemon",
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
                            crate::OpData::ReturnToHand {
                                iid: ctx.game.test_reference(1),
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &LINKER, &OWN_BOUNCER, &OPP_BOUNCER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT22-058"]));
        g.players[0].battle.push(inst(2, &["T-OBNC"]));
        g.players[0].hand = vec!["T-LNK".into()];
        let mut e = Engine::new(g, &reg);
        // Drive the REAL grant: link into Dreammon, protect Dreammon itself (iid 1).
        let mut r = e.act(Action::Link {
            player: 0,
            source: LinkSource::Hand(0),
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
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
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(
            e.committed().players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"BT22-058".to_string()),
            "your OWN effect still returns the protected Digimon to hand"
        );
        // Opponent side: a fresh board with the scoped buff live; THEIR bounce is blocked.
        let mut g2 = Game::new();
        g2.turn = 1;
        g2.phase = Phase::Main;
        g2.turn_count = 6;
        g2.memory = -5;
        g2.next_iid = 40;
        let mut me2 = inst(1, &["BT22-058"]);
        me2.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::ReturnByOpponentEffects),
            crate::DurationData::UntilNextTurn,
        ));
        g2.players[0].battle.push(me2);
        g2.players[1].battle.push(inst(10, &["T-PBNC"]));
        let mut e2 = Engine::new(g2, &reg);
        let mut r2 = e2.act(Action::ActivateMain { iid: 10 });
        let mut guard = 0;
        while r2 == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r2 = e2.answer_choice(Answer::Bool(true));
        }
        assert!(
            e2.committed().players[0].battle.iter().any(|i| i.iid == 1),
            "the OPPONENT's effect can't return the protected Digimon"
        );
    }

    // [Link Effect] [When Linking]: Dreammon plugged into an [Appmon] host ＜De-Digivolve 1＞s an
    // opponent Digimon (trashing its top digivolution card).
    #[test]
    fn when_linking_dedigivolves_opponent() {
        let reg = Registry::new(vec![&CARD, &HOST, &FOE5, &FOE4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-HOST"]));
        g.players[0].hand = vec!["BT22-058".into()]; // Dreammon as a link card
        g.players[1].battle.push(inst(10, &["T-FOE4", "T-FOE5"])); // Lv.5 over Lv.4 → has a card to trash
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
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let foe = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("foe on field");
        assert_eq!(
            foe.stack(),
            vec!["T-FOE4"],
            "＜De-Digivolve 1＞ trashed the top digivolution card"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            5000 + 3000,
            "[Link DP] +3000 applied"
        );
    }
}
