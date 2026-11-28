//! ST13-06 RagnaLoardmon（ラグナロードモン） — Red/Black Digimon, Lv.7, DP 15000, play cost 15, Mega,
//! [Unique]/[Legend-Arms], Virus.
//! Digivolve: cost 6 from a Lv.6 Red OR Black.
//! Effect: [Special Digivolution Condition] [DNA Digivolve] 0 from red Lv.6 + black Lv.6
//!         [When Digivolving] ＜Blitz＞ (This Digimon can attack when your opponent has 1 or more
//!         memory.) When DNA digivolving, for every 4 cards in this Digimon's digivolution cards,
//!         delete 1 of your opponent's Digimon with a play cost of 20 or less and trash the top
//!         card of your opponent's security stack.
//!         [All Turns][Once Per Turn] When a card is removed from a player's security stack,
//!         unsuspend this Digimon.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st13_06::DELETE_LE20;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(self_iid) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::then_sequence(
        vec![Op::Blitz {
            attacker: self_iid.clone(),
        }],
        move |ctx, _| after_blitz(ctx, self_iid),
    ))
}

fn after_blitz(ctx: &Ctx, self_iid: Iid) -> RunResult {
    let mut ops = Vec::new();
    if matches!(ctx.event.clone(), Event::Digivolved { dna: true, .. }) {
        let times = (digivolution_card_count(ctx.game, self_iid) / 4) as u8;
        if times > 0 {
            let opponent = 1 - ctx.controller;
            let targets = ctx.pick_digimons_prompt(
                Filter::opponent_digimon().max_play_cost(20),
                times,
                times,
                &DELETE_LE20,
            )?;
            let batch_targets = targets;
            ops.extend(
                Simultaneous::Delete {
                    targets: batch_targets,
                }
                .into_ops(),
            );
            ops.push(Op::TrashSecurityTop {
                player: opponent,
                n: times,
            });
        }
    }
    Ok(Outcome::Sequence(ops))
}

fn when_security_removed(ctx: &Ctx) -> RunResult {
    match ctx.self_iid.clone() {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::Unsuspend { iid }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    blitz_effects: &[0],
    number: "ST13-06",
    name: "ラグナロードモン",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Red, Color::Black],
    attribute: Attribute::Virus,
    level: CardNumber::new(7),
    dp: CardNumber::new(15000),
    play_cost: CardNumber::new(15),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(6),
            cost: 6,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(6),
            cost: 6,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    dna: &[DnaReq {
        left: DnaSourceSpec {
            color: Some(Color::Red),
            level: Some(6),
        },
        right: DnaSourceSpec {
            color: Some(Color::Black),
            level: Some(6),
        },
        cost: 0,
    }],
    traits: &[crate::TypeTrait::UNIQUE, crate::TypeTrait::LEGEND_ARMS],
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
                "[When Digivolving] ＜Blitz＞ (This Digimon can attack when your opponent has 1 or more memory.) When DNA digivolving, for every 4 cards in this Digimon's digivolution cards, delete 1 of your opponent's Digimon with a play cost of 20 or less and trash the top card of your opponent's security stack.",
                "【進化時】≪進撃≫（メモリーが相手側の1以上のとき、このデジモンはアタックできる）。ジョグレス進化していたとき、このデジモンの進化元4枚ごとに、登場コスト20以下の相手のデジモン1体を消滅させ、相手のセキュリティを上から1枚破棄する。",
                "【進化時】《進擊》（記憶體在對方的1以上時，此數碼寶貝可進行攻擊）。合體進化時，此數碼寶貝每有4張進化元，消滅對方1隻登場消耗值20以下的數碼寶貝，從對方安全區最上面廢除1張卡片。",
                "【进化时】《进击》（当内存值为对方的1或更多时，此数码宝贝可以进行攻击）。当进行了合步进化时，此数码宝贝每有4张进化源，消灭对方1只登场费用不高于20的数码宝贝，丢弃对方安防区最上方的1张卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns][Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns][Once Per Turn] When a card is removed from a player's security stack, unsuspend this Digimon.",
                "【お互いのターン】[ターンに1回]自分か相手のセキュリティが減ったとき、このデジモンをアクティブにする。",
                "【雙方回合】［每回合1次］我方或對方安全區卡片減少時，將此數碼寶貝置為活動狀態。",
                "【双方的回合】[每回合1次]当我方或对方的安防卡牌减少时，将此数码宝贝转换为活跃状态。",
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
            When::WhenSecurityRemoved,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| when_security_removed(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static RED6: CardDef = CardDef {
        number: "T-RED6",
        name: "Red6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static BLACK6: CardDef = CardDef {
        number: "T-BLACK6",
        name: "Black6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5), // ≤20 → a legal delete target
        ..CardDef::EMPTY
    };
    // An actor whose [Main] trashes the top of p1's security stack (drives WhenSecurityRemoved).
    static SEC_TRASHER: CardDef = CardDef {
        number: "T-SECTR",
        name: "SecTrasher",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TrashSecurityTop { player: 1, n: 1 },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn reg() -> Registry {
        Registry::new(vec![&CARD, &RED6, &BLACK6, &FILL, &OPP, &SEC_TRASHER])
    }

    #[test]
    fn normal_digivolve_grants_blitz_without_dna_delete() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.players[0].battle.push(stack_of(1, &["T-RED6"])); // red Lv.6 base (normal digivolve)
        g.players[0].hand = vec!["ST13-06".into()];
        g.players[1].battle.push(stack_of(50, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle
        );
        assert!(crate::has_keyword(e.committed(), &reg, 1, Property::Blitz));
        // Non-DNA → no delete.
        assert!(e.committed().players[1].battle.iter().any(|i| i.iid == 50));
    }

    #[test]
    fn dna_digivolve_deletes_le20_and_trashes_security() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        // Two DNA sources, each carrying one extra digivolution card → merged stack of 5
        // (count 4 → floor(4/4) = 1 unit).
        g.players[0].battle.push(stack_of(1, &["T-FILL", "T-RED6"])); // left: red Lv.6
        g.players[0]
            .battle
            .push(stack_of(2, &["T-FILL", "T-BLACK6"])); // right: black Lv.6
        g.players[0].hand = vec!["ST13-06".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // the §8-2-3 draw-1 has a card
        g.players[1].battle.push(stack_of(50, &["T-OPP"])); // ≤20 cost → deletable
        g.players[1].security = vec!["T-FILL".into(), "T-FILL".into()];
        g.next_iid = 100;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [1, 2],
        });
        // The DNA branch picks 1 opponent ≤20 to delete.
        assert_eq!(r, StepResult::AwaitDecision);
        let host = e.game().players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("ST13-06"))
            .unwrap();
        assert!(crate::has_keyword(
            e.game(),
            &reg,
            host.iid,
            Property::Blitz
        ));
        r = e.answer_choice(Answer::Iids(vec![50]));
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().all(|i| i.iid != 50),
            "opp ≤20 deleted"
        );
        assert_eq!(c.players[1].security.len(), 1, "one security card trashed");
        // RagnaLoardmon (new instance) has ＜Blitz＞.
        let ragna = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("ST13-06"))
            .expect("RagnaLoardmon on field");
        assert!(crate::has_keyword(c, &reg, ragna.iid, Property::Blitz));
    }

    #[test]
    fn unsuspends_when_a_security_card_is_removed() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        let mut ragna = stack_of(1, &["ST13-06"]);
        ragna.suspended = true; // suspended → the trigger should unsuspend it
        g.players[0].battle.push(ragna);
        let mut actor = stack_of(2, &["T-SECTR"]);
        actor.played_this_turn = false;
        g.players[0].battle.push(actor);
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
        let ragna = e.committed().players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("RagnaLoardmon alive");
        assert!(
            !ragna.suspended,
            "unsuspended by the security-removed trigger"
        );
    }
}
