//! BT12-055 Dinobeemon（ディノビーモン） — Green/Blue Digimon, Lv.5, DP 8000, play cost 8, Ultimate, Free, [Mutant].
//! Digivolve: Green/Blue Lv.4: Cost 4.
//! [Effect] [Special Digivolution Condition] [DNA Digivolve] 0 from blue Lv.4 + green Lv.4
//!            (Digivolve unsuspended with the 2 specified Digimon stacked on top of each other.)
//!          [When Digivolving] If DNA digivolving, suspend 1 of your opponent's Digimon, and this
//!            Digimon gets +3000 DP for the turn. Then, this Digimon may attack an opponent's Digimon.
//! [Inherited] [Your Turn][Once Per Turn] When one of your Digimon with [Imperialdramon] in its name
//!             or the [Free] trait deletes an opponent's Digimon in battle, trash the top card of your
//!             opponent's security stack.
//! [Security] (none)
//!
//! - DNA: blue Lv.4 + green Lv.4 (`DnaReq`, cost 0). The printed Green/Blue Lv.4 cost-4 line also stands.
//!
//! References: Q2181, Q4706, §14.

use crate::card_query::catalog::bt12_055 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt12_055::SUSPEND_PICK;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Event::Digivolved { dna, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    let mut ops: Vec<Op> = Vec::new();
    // "If DNA digivolving, suspend 1 of your opponent's Digimon, and this Digimon gets +3000 DP."
    if dna {
        if let Some(target) =
            ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_PICK)?
        {
            ops.push(Op::Suspend { iid: target });
        }
        ops.push(Op::ModifyDp {
            iid: me.clone(),
            delta: 3000,
            duration: Duration::ThisTurn,
        });
    }
    // "Then, this Digimon may attack an opponent's Digimon." (Q4706: unconditional — fires even on a
    // non-DNA digivolve. Q2181: no attackable opponent Digimon → ends without an attack.)
    let attack_me = me.clone();
    let attack = move |_: &Ctx, _: &Applied| {
        Ok(Outcome::Sequence(vec![Op::OptionalDigimonAttack {
            attacker: attack_me,
            scope: OptionalAttackScope::Digimon,
            end_of_turn: false,
        }]))
    };
    if ops.is_empty() {
        Ok(Outcome::Sequence(vec![Op::OptionalDigimonAttack {
            attacker: me,
            scope: OptionalAttackScope::Digimon,
            end_of_turn: false,
        }]))
    } else {
        Ok(Outcome::then_sequence(ops, attack))
    }
}

fn inherited_ally_battle_deletion(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
        player: opp,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT12-055",
    name: "ディノビーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Blue],
    attribute: Attribute::Free,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MUTANT],
    dna: &[DnaReq {
        left: DnaSourceSpec {
            color: Some(Color::Blue),
            level: Some(4),
        },
        right: DnaSourceSpec {
            color: Some(Color::Green),
            level: Some(4),
        },
        cost: 0,
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] If DNA digivolving, suspend 1 of your opponent’s Digimon, and this Digimon gets +3000 DP for the turn. Then, this Digimon may attack an opponent's Digimon.",
                "【進化時】ジョグレス進化していたとき、相手のデジモン1体をレストさせ、このターンの間、このデジモンをDP+3000。その後、このデジモンで相手のデジモンにアタックできる。",
                "【進化時】合體進化時，使對方1隻數碼寶貝休息，在這個回合，此數碼寶貝的DP值+3000。之後，可使用此數碼寶貝攻擊對方的數碼寶貝。",
                "【进化时】当进行了合步进化时，将对方的1只数码宝贝转换为休息状态，本回合中，此数码宝贝的DP+3000。此后，可以用此数码宝贝攻击对方的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When one of your Digimon with [Imperialdramon] in its name or the [Free] trait deletes an opponent's Digimon in battle, trash the top card of your opponent's security stack.",
                "【自分のターン】[ターンに1回]名称に「インペリアルドラモン」を含むか特徴に「フリー」を持つ自分のデジモンがバトルで相手のデジモンを消滅させたとき、相手のセキュリティを上から1枚破棄する。",
                "【我方回合】［每回合1次］我方名稱包含「帝皇龍甲獸」或擁有「自由種」特徵的數碼寶貝在對戰中消滅對方的數碼寶貝時，從對方安全區最上面廢除1張卡片。",
                "【我方的回合】[每回合1次]当我方名称中包含“帝皇龙甲兽”或拥有“自由”特征的数码宝贝通过战斗消灭对方数码宝贝时，丢弃对方安防区最上方的1张卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::OnAnyDeletion,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(|ctx| {
                    common::opponent_digimon_deleted_in_battle_by(ctx, |facts| {
                        facts.matches_name(&query::NAME_CONTAINS_1)
                            || facts.matches_trait(&query::TRAIT_EXACT_1)
                    })
                })),
                run: |ctx| inherited_ally_battle_deletion(ctx),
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

    static BLUE4: CardDef = CardDef {
        number: "T-B4",
        name: "Blue4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static GREEN4: CardDef = CardDef {
        number: "T-G4",
        name: "Green4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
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

    // [When Digivolving] via DNA: suspend an opponent Digimon + this gets +3000; the optional attack
    // half follows (declined here).
    #[test]
    fn dna_digivolve_suspends_and_buffs() {
        let reg = Registry::new(vec![&CARD, &BLUE4, &GREEN4, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-B4"]));
        g.players[0].battle.push(inst(2, &["T-G4"]));
        g.players[0].hand = vec!["BT12-055".into()];
        g.players[0].deck = vec!["T-B4".into(); 3];
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [1, 2],
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // The mandatory suspend pick (min 1) chooses iid 10; the OPTIONAL attack pick
                // (min 0, OptionalDigimonAttack) is declined with an empty selection.
                DecisionKind::ChooseDigimon { min, .. } if min >= 1 => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChooseDigimon { .. } => {
                    assert!(
                        e.game().players[1]
                            .battle
                            .iter()
                            .find(|i| i.iid == 10)
                            .unwrap()
                            .suspended
                    );
                    let iid = e.game().players[0].battle[0].iid;
                    assert_eq!(crate::effective_dp(e.game(), &reg, iid), 11000);
                    e.answer_choice(Answer::Iids(vec![]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // The opponent Digimon was suspended.
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended),
            "DNA digivolve suspended an opponent Digimon"
        );
        // The DNA result is a NEW merged instance (its own next_iid, not a source iid); locate it by
        // its top (BT12-055). It gained +3000 DP for the turn (8000 base + 3000).
        let dna_iid = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT12-055"))
            .map(|i| i.iid)
            .expect("DNA result on the board");
        assert_eq!(
            crate::effective_dp(c, &reg, dna_iid),
            11000,
            "+3000 DP for the turn"
        );
    }

    // inherited [Your Turn][Once Per Turn]: an ally [Free] Digimon's battle win trashes opp security top.
    #[test]
    fn inherited_ally_win_trashes_security() {
        static FREE_WINNER: CardDef = CardDef {
            number: "T-FW",
            name: "Freewinmon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(6),
            dp: CardNumber::new(12000),
            play_cost: CardNumber::new(12),
            // the attribute cell, as on every real [Free] card — §2-3-2 makes it a trait, so `base_traits` sees it.
            attribute: Attribute::Free,
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &FREE_WINNER, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 50;
        // A buried Dinobeemon (inherited box live) under a vanilla green Lv.6 — and a SEPARATE [Free]
        // winner that wins a battle.
        g.players[0].battle.push(inst(1, &["BT12-055", "T-FW"])); // the observer carrier ([Free] top)
        g.players[0].battle.push(inst(2, &["T-FW"])); // a SECOND [Free] Digimon that attacks
        g.players[1]
            .battle
            .push(Instance::new(10, vec!["T-FOE".into()]).with_suspended(true));
        g.players[1].security = vec![
            SecCard {
                card: "T-FOE".into(),
                faceup: false,
            },
            SecCard {
                card: "T-FOE".into(),
                faceup: false,
            },
        ];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Digimon(10),
        });
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "foe deleted in battle"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "opp security top trashed by the inherited box"
        );
    }
    #[test]
    fn non_dna_attack_is_independent_and_may_cross_zero() {
        let reg = Registry::new(vec![&CARD, &BLUE4, &FOE]);
        for accept in [false, true] {
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.turn_count = 3;
            g.memory = 1;
            g.next_iid = 20;
            g.players[0].battle.push(inst(1, &[BLUE4.number]));
            g.players[0].hand = vec![CARD.number.into()];
            g.players[0].deck = vec![BLUE4.number.into(); 2];
            g.players[1]
                .battle
                .push(inst(10, &[FOE.number]).with_suspended(true));
            let mut e = Engine::new(g, &reg);
            assert_eq!(
                e.act(Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1
                }),
                StepResult::AwaitDecision
            );
            assert_eq!(e.game().memory, -3);
            assert_eq!(crate::effective_dp(e.game(), &reg, 1), 8000);
            assert!(
                matches!(&e.decision().unwrap().kind, DecisionKind::ChooseDigimon { options, min:0, .. } if options == &[10])
            );
            assert_eq!(
                e.answer_choice(Answer::Iids(if accept { vec![10] } else { vec![] })),
                StepResult::Idle
            );
            assert_eq!(
                e.committed().players[1].battle.iter().any(|i| i.iid == 10),
                !accept
            );
        }
    }
}
