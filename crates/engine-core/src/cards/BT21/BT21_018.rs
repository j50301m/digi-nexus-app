//! BT21-018 DoGatchmon（ドガッチモン） — Digimon / Red·Green / Lv.4 / DP 6000 / play 6 / Sup./Appmon / Social /
//!   [Super Search]·[Hero].
//! Digivolve: 赤緑 Lv.3から3; 全 並から3 (rainbow circle; no color restriction).
//! [Effect]
//!   [Special Digivolution Condition] [App Fusion] [Gatchmon] & [Navimon] & [Tweetmon]: Cost 0 (If 2
//!     such cards are linked together, stack the link card on top and digivolve.)
//!   ＜Rush＞ ＜Raid＞
//!   [Your Turn] [Once Per Turn] When this Digimon gets linked, it may attack.
//!   [Link DP] +3000 DP
//! [Link Effect] ＜Link＞ [Appmon] trait: Cost 2. [When Linking] This Digimon may attack.
//! [Security] (none)
//! Q&A: Q4527 — App Fusion with 3 named materials = any 2 DISTINCT of the 3 (base + link), 6 ordered
//!   `{from,link}` combinations. Q4528 — when this card's [Your Turn] "gets linked → attack" and a
//!   linked DoGatchmon's [When Linking] "may attack" trigger together, you may only declare 1 attack
//!   (no new attack declaration during an attack).
//!
//! - `[App Fusion]` (§8-4): 3 materials pairwise = 6 `AppFusionReq` lines, cost 0 (Q4527).

use crate::cards::prelude::*;

/// The optional host attack shared by the `[When Linking]` (link-card side) and N7 (host side) boxes.
fn host_may_attack(host: Iid) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::OptionalDigimonAttack {
        attacker: host,
        scope: OptionalAttackScope::default(),
        end_of_turn: false,
    }]))
}

/// `[Link Effect] [When Linking]`: the just-linked card's host may attack.
fn when_linking_may_attack(ctx: &Ctx) -> RunResult {
    let Some(host) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    host_may_attack(host)
}

/// N7 `[Your Turn][Once Per Turn]` "when THIS Digimon (the host) gets linked, it may attack".
fn when_linked_may_attack(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::Linked { ref members } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(host) = ctx
        .self_iid
        .clone()
        .clone()
        .filter(|host| members.iter().any(|m| m.host == *host))
    else {
        return Ok(Outcome::Nothing);
    };
    host_may_attack(host)
}

pub static CARD: CardDef = CardDef {
    number: "BT21-018",
    name: "ドガッチモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Green],
    // App form supplies its printed form and Appmon traits.
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // Printed rainbow circle: any-color 並, cost 3. Form is a trait.
        DigivolveReq {
            traits: &["並"],
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::SUPER_SEARCH, crate::TypeTrait::HERO],
    attribute: Attribute::Social,
    form: Form::AppSuper,
    // §8-4: "[Gatchmon] & [Navimon] & [Tweetmon]: Cost 0" — every ordered link-card/source pair of the
    // three materials (any 2 distinct, Q4527).
    app_fusion: &[
        AppFusionReq {
            link_card: "ナビモン",
            from_name: "ガッチモン",
            cost: 0,
        },
        AppFusionReq {
            link_card: "ツブモン",
            from_name: "ガッチモン",
            cost: 0,
        },
        AppFusionReq {
            link_card: "ガッチモン",
            from_name: "ナビモン",
            cost: 0,
        },
        AppFusionReq {
            link_card: "ツブモン",
            from_name: "ナビモン",
            cost: 0,
        },
        AppFusionReq {
            link_card: "ガッチモン",
            from_name: "ツブモン",
            cost: 0,
        },
        AppFusionReq {
            link_card: "ナビモン",
            from_name: "ツブモン",
            cost: 0,
        },
    ],
    link_dp: 3000,
    link: Some(LinkReq {
        min_level: None,
        traits: &["アプモン"],
        name: None,
        cost: 2,
        name_exact: None,
        in_text: None,
    }),
    properties: &[Property::Rush, Property::Raid],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When this Digimon gets linked, it may attack.",
                "【自分のターン】[ターンに1回]このデジモンがリンクしたとき、このデジモンでアタックできる。",
                "【我方回合】［每回合1次］此數碼寶貝連線時，可以使用此數碼寶貝進行攻擊。",
                "【我方的回合】[每回合1次]当此数码宝贝进行链接时，可以用此数码宝贝进行攻击。",
            ),
        },
        EffectText {
            passive: &[],
            id: "link-1",
            registrations: &[0],
            section: EffectSection::Link,
            heading: Some(PromptText::new(
                "[When Linking]",
                "【リンク時】",
                "【連線時】",
                "【链接时】",
            )),
            text: PromptText::new(
                "[When Linking] This Digimon may attack.",
                "【リンク時】このデジモンでアタックできる。",
                "【連線時】可以使用此數碼寶貝進行攻擊。",
                "【链接时】可以用此数码宝贝进行攻击。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenLinking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Link,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_linking_may_attack(ctx),
            },
        ),
        Effect::new(
            When::AnyLinked,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| when_linked_may_attack(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Q4527: exactly the 6 ordered pairs of the 3 distinct materials.
    #[test]
    fn app_fusion_six_combinations() {
        assert_eq!(CARD.app_fusion.len(), 6);
        assert!(CARD.app_fusion.iter().all(|r| r.cost == 0));
        let pairs: Vec<(&str, &str)> = CARD
            .app_fusion
            .iter()
            .map(|r| (r.link_card, r.from_name))
            .collect();
        for a in ["ガッチモン", "ナビモン", "ツブモン"] {
            for b in ["ガッチモン", "ナビモン", "ツブモン"] {
                assert_eq!(
                    pairs.contains(&(a, b)),
                    a != b,
                    "ordered distinct pair only: {a} & {b}"
                );
            }
        }
        assert!(
            CARD.properties.contains(&Property::Rush) && CARD.properties.contains(&Property::Raid)
        );
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "no dual-colour AND line"
        );
    }

    #[test]
    fn base_dp_does_not_include_link_bonus() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-018"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 6000, "base DP on top");
    }

    static LINKER: CardDef = CardDef {
        number: "T-LINK",
        name: "Linkmon",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(0),
        link: Some(LinkReq {
            min_level: Some(3),
            traits: &[],
            name: None,
            cost: 0,
            name_exact: None,
            in_text: None,
        }),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    // N7: a card linked ONTO DoGatchmon (host) opens the optional host attack (Q4528).
    #[test]
    fn linked_host_may_attack() {
        let reg = Registry::new(vec![&CARD, &LINKER, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        // DoGatchmon (9000, ＜Rush＞) on the field, unsuspended.
        g.players[0].battle.push(inst(1, &["BT21-018"]));
        g.players[0].hand = vec!["T-LINK".into()];
        g.players[0].deck = vec!["T-LINK".into(); 3];
        // A SUSPENDED opponent Digimon (a normal Digimon attack can only target a suspended foe).
        let mut opp = inst(10, &["T-OPP"]);
        opp.suspended = true;
        g.players[1].battle.push(opp);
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
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10])) // the host attacks the opponent Digimon
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the 9000 DoGatchmon attacked and deleted the 3000 opponent when it got linked"
        );
    }

    static HOST_APPMON: CardDef = CardDef {
        number: "T-HOSTAPP",
        name: "Hostappmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::APPMON],
        ..CardDef::EMPTY
    };

    // `[Link Effect] [When Linking]`: DoGatchmon itself becomes the LINK card, attaching onto a host
    // with the [Appmon] trait — the HOST (not DoGatchmon) gets the optional attack.
    #[test]
    fn when_linking_host_may_attack() {
        let reg = Registry::new(vec![&CARD, &HOST_APPMON, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-HOSTAPP"])); // the host (unsuspended, [Appmon])
        g.players[0].hand = vec!["BT21-018".into()]; // DoGatchmon plays as the link card
        let mut opp = inst(10, &["T-OPP"]);
        opp.suspended = true;
        g.players[1].battle.push(opp);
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
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the host attacked and deleted the opponent Digimon when DoGatchmon linked onto it"
        );
    }
}
