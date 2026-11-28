//! BT18-014 Gigasmon（ギガスモン） — digimon / red / Lv.4 / DP 6000 / play 6 / Hybrid / Variable / [Mineral].
//! Digivolve: colors red; cost 3; level 3.
//! Digivolve: colors red; cost 3; level null.
//! Effect: [特殊進化] 〔進化〕「グロットモン」:コスト1
//! 【登場時】【進化時】ターン終了まで、自分のデジモン1体は≪速攻≫を得る。
//! Inherited: 【アタック時】[ターンに1回]DP3000以下の相手のデジモン1体を消滅させる。
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_014::DELETE_PICK;
use crate::decision::prompt::catalog::bt18_014::RUSH_PICK;

/// `[On Play]`/`[When Digivolving]`: 1 of your Digimon gains ＜Rush＞ for the turn.
fn grant_rush(ctx: &Ctx) -> RunResult {
    match ctx.pick_digimon_prompt(Filter::your_digimon(), false, &RUSH_PICK)? {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::GrantKeyword {
            targets: vec![iid],
            keyword: Kw::Rush,
            duration: Duration::ThisTurn,
        }])),
        None => Ok(Outcome::Nothing),
    }
}

/// inherited `[When Attacking][OPT]`: delete 1 opponent Digimon with 3000 DP or less.
fn inherited_delete(ctx: &Ctx) -> RunResult {
    match ctx.pick_digimon_prompt(
        Filter::opponent_digimon()
            .max_dp(CardNumber::new(3000_i32).plus(ctx.dp_deletion_cap_bonus())),
        false,
        &DELETE_PICK,
    )? {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::Delete { iid }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT18-014",
    name: "ギガスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    form: Form::Hybrid,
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
        // [Special Digivolution Condition] [Digivolve] [Grumblemon]: Cost 1 (exact Digimon name).
        DigivolveReq {
            cost: 1,
            name_exact: Some("グロットモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MINERAL],
    attribute: Attribute::Variable,
    // E2 COLOUR spirit: digivolve from hand onto one of your RED Tamers (treated as a Lv.3 red
    // Digimon) for the printed Lv.3 line cost (3).
    digivolve_onto_tamer: &[SpiritEvolution {
        method: TamerEvolutionMethod::Requirement {
            printed_cost_level: 3,
        },
        color: Some(Color::Red),

        cost: SpiritCost::PrintedLine,
        ..SpiritEvolution::EMPTY
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] Delete 1 of your opponent's Digimon with 3000 DP or less.",
                "【アタック時】[ターンに1回]DP3000以下の相手のデジモン1体を消滅させる。",
                "【攻擊時】［每回合1次］消滅對方1隻DP值3000以下的數碼寶貝。",
                "【攻击时】[每回合1次]消灭对方1只DP不高于3000的数码宝贝。",
            ),
        },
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
                "[On Play] [When Digivolving] 1 of your Digimon gains ＜Rush＞ for the turn.",
                "【登場時】【進化時】ターン終了まで、自分のデジモン1体は≪速攻≫を得る。",
                "【登場時】【進化時】在回合結束前，我方1隻數碼寶貝獲得《速攻》。",
                "【登场时】【进化时】直到回合结束为止，我方的1只数码宝贝获得《速攻》效果。",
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
                run: |ctx| grant_rush(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| grant_rush(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_delete(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A red Tamer for the COLOUR spirit line (onto any red Tamer at the printed Lv.3 cost).
    static RED_TAMER: CardDef = CardDef {
        number: "T-RT",
        name: "神原拓也",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static RED3: CardDef = CardDef {
        number: "T-R3",
        name: "Red3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SMALL: CardDef = CardDef {
        number: "T-SM",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // COLOUR spirit: Gigasmon digivolves from hand onto a red Tamer (printed Lv.3 cost 3) and grants
    // ＜Rush＞ to a chosen Digimon for the turn.
    #[test]
    fn spirit_evolves_onto_red_tamer_and_grants_rush() {
        let reg = Registry::new(vec![&CARD, &RED_TAMER, &RED3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-RT"])); // a red Tamer (the spirit source)
        g.players[0].battle.push(inst(2, &["T-R3"])); // a friendly Digimon to gain ＜Rush＞
        g.players[0].hand = vec!["BT18-014".into()];
        g.players[0].deck = vec!["T-R3".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2]))
                }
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
            .expect("host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("BT18-014"),
            "Gigasmon spirit-evolved onto the red Tamer"
        );
        assert!(
            crate::has_keyword(c, &reg, 2, Property::Rush),
            "the chosen Digimon gained ＜Rush＞"
        );
    }

    // effect[0] [On Play]: same body, driven via a direct play from hand.
    #[test]
    fn on_play_grants_rush() {
        let reg = Registry::new(vec![&CARD, &RED3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT18-014".into()];
        g.players[0].battle.push(inst(2, &["T-R3"])); // a friendly Digimon to gain ＜Rush＞
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 2, Property::Rush),
            "the chosen Digimon gained ＜Rush＞ from the [On Play]"
        );
    }

    // Inherited [When Attacking]: an inherited Gigasmon under a top carrier attacks → delete a ≤3000 opp.
    #[test]
    fn inherited_deletes_le3000_on_attack() {
        static CARRIER: CardDef = CardDef {
            number: "T-CAR",
            name: "Carriermon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &CARRIER, &SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 30;
        let mut a = inst(1, &["BT18-014", "T-CAR"]);
        a.entered_turn = 0;
        g.players[0].battle.push(a);
        let mut foe = inst(20, &["T-SM"]); // 3000 DP (≤3000)
        foe.suspended = true;
        g.players[1].battle.push(foe);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(20),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&20) => {
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "the ≤3000 opp Digimon was deleted"
        );
    }
}
