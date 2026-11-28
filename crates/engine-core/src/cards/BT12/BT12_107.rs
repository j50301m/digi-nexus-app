//! BT12-107 Laplace's Demon（ラプラスの魔） — Black Option, play cost 1.
//! Effect: [Main] Until the end of your opponent's turn, 1 of your opponent's Digimon gains
//!         "[Start of Your Main Phase] This Digimon attacks."
//! Inherited: (none)
//! Security: [Security] Add this card to its owner's hand.
//!
//! References: Q2243, Q2245, §11-2.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt12_107::GRANT_PICK;

fn main_laplace(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &GRANT_PICK)? {
            Some(iid) => Outcome::Sequence(vec![Op::GrantEffect {
                targets: vec![iid],
                source: "BT12-107".to_string(),
                effect_idx: 1, // the granted "This Digimon attacks" body below
                expires: Duration::UntilNextTurn,
            }]),
            None => Outcome::Nothing,
        },
    )
}

/// Granted `[Start of Your Main Phase]` body: the host attacks (re-enters real §11-2 via ForceAttack).
fn granted_attacks(ctx: &Ctx) -> RunResult {
    match ctx.self_iid.clone() {
        Some(host) => Ok(Outcome::Sequence(vec![Op::ForceAttack {
            attacker: host,
            end_of_turn: false,
            suspend: true,
            digimon_only: false,
        }])),
        None => Ok(Outcome::Nothing),
    }
}

fn security_laplace(_ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::ReturnThisSecurityCard]))
}

pub static CARD: CardDef = CardDef {
    number: "BT12-107",
    name: "ラプラスの魔",
    card_type: CardType::Option,
    colors: &[Color::Black],
    play_cost: CardNumber::new(1),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-hand",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Add this card to its owner's hand.",
                "【セキュリティ】このカードを手札に加える。",
                "【安全區】將這張卡片加入手牌。",
                "【安防】此卡牌加入手牌。",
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
                "[Main] Until the end of your opponent's turn, 1 of your opponent's Digimon gains \"[Start of Your Main Phase] This Digimon attacks.\"",
                "【メイン】次の相手のターン終了まで、相手のデジモン1体に「【自分のメインフェイズ開始時】このデジモンでアタックする。」の効果を与える。",
                "【主要】在下一個對方回合結束前，造成對方1隻數碼寶貝「【我方主要階段開始時】使用此數碼寶貝進行攻擊。」的效果。",
                "【主要】直到下个对方的回合结束为止，给与对方的1只数码宝贝“【我方的主要阶段开始时】用此数码宝贝进行攻击。”效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "granted-1",
            registrations: &[1],
            section: EffectSection::Granted,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] This Digimon attacks.",
                "【自分のメインフェイズ開始時】このデジモンでアタックする。",
                "【我方主要階段開始時】使用此數碼寶貝進行攻擊。",
                "【我方的主要阶段开始时】用此数码宝贝进行攻击。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_laplace(ctx),
        }),
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Granted,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| granted_attacks(ctx),
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_laplace(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLACK: CardDef = CardDef {
        number: "T-BLK",
        name: "Blackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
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

    // [Main]: grant the forced-attack body to an opponent Digimon.
    #[test]
    fn main_grants_forced_attack_body() {
        let reg = Registry::new(vec![&CARD, &BLACK, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT12-107".into()];
        g.players[0].battle.push(inst(1, &["T-BLK"])); // §4-22 black
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        g.players[1].battle.push(inst(11, &["T-FOE"])); // 2 targets → real choice
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![10]));
        }
        let c = e.committed();
        let foe = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("alive");
        assert!(
            foe.installed()
                .iter()
                .any(|i| i.source == "BT12-107" && i.effect_idx == 1),
            "the forced-attack body is installed on the chosen opponent Digimon"
        );
    }

    // The granted body forces the opponent's Digimon to attack on the opponent's main start. With p0
    // (the user) at 0 security, the forced player-attack wins for p1.
    #[test]
    fn granted_forces_attack_on_opponents_main() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn
        g.phase = Phase::Breeding; // advance lands on Main → fires [Start of Your Main Phase]
        g.turn_count = 3;
        let mut atk = inst(1, &["T-FOE"]);
        atk.installed_mut().push(Installed {
            display_origin: None,
            id: 0,
            granter: None,
            granted_source: None,
            source: "BT12-107".to_string(),
            effect_idx: 1,
            expires: crate::DurationData::UntilNextTurn,
        });
        g.players[1].battle.push(atk);
        // p0 (the user) has no security → the forced player-attack wins for p1.
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert_eq!(
            c.winner(),
            Some(1),
            "forced attack on a 0-security player wins for p1"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "attacker suspended"
        );
    }

    // [Security]: add this card to its owner's hand.
    #[test]
    fn security_adds_to_hand() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 100;
        g.players[1].battle.push(inst(1, &["T-FOE"])); // p1 attacker
        g.players[0].security = vec!["BT12-107".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"BT12-107".to_string()),
            "added to owner's hand"
        );
        assert!(c.players[0].security.is_empty(), "left the security stack");
    }
    #[test]
    fn both_granted_main_attacks_remain_mandatory_after_an_earlier_main_cost() {
        static DRAIN: CardDef = CardDef {
            number: "T-DRAIN",
            name: "Main cost",
            card_type: CardType::Tamer,
            effects: &[Effect::new(
                When::StartOf(Phase::Main),
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::GainMemory {
                                player: ctx.controller,
                                delta: -1,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let sephirothmon = &crate::cards::card_bt12_065::CARD;
        let reg = Registry::new(vec![&CARD, sephirothmon, &FOE, &DRAIN]);
        for donor in [CARD.number, sephirothmon.number] {
            let mut g = Game::new();
            g.turn = 1;
            g.phase = Phase::Breeding;
            g.turn_count = 3;
            g.next_iid = 20;
            let mut host = inst(1, &[FOE.number]);
            host.installed_mut().push(Installed {
                display_origin: None,
                id: 0,
                granter: None,
                granted_source: None,
                source: donor.into(),
                effect_idx: 1,
                expires: crate::DurationData::UntilNextTurn,
            });
            g.players[1].battle.push(host);
            g.players[1].battle.push(inst(2, &[DRAIN.number]));
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::AdvancePhase);
            for _ in 0..8 {
                if r != StepResult::AwaitDecision {
                    break;
                }
                let DecisionKind::ChoosePendingEffect { options } = &e.decision().unwrap().kind
                else {
                    panic!(
                        "mandatory attacks have no decline question: {:?}",
                        e.decision()
                    );
                };
                let index = options
                    .iter()
                    .position(|p| p.card == DRAIN.number)
                    .unwrap_or(0);
                r = e.answer_choice(Answer::Number(index as i32));
            }
            assert_eq!(r, StepResult::Idle);
            assert_eq!(
                e.committed().memory,
                1,
                "p1 cost moves memory to p0 before the forced attack"
            );
            assert_eq!(e.committed().winner(), Some(1));
            assert!(e.committed().players[1].battle[0].suspended);
        }
    }
}
