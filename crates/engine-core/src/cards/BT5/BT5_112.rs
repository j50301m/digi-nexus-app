//! BT5-112 Omnimon Zwart Defeat（オメガモン ズワルトDEFEAT） — White Digimon, Lv.7, DP 13000, play cost 15, Mega, [Holy Warrior],
//! Virus.
//! Digivolve: Black/Purple Lv.6: Cost 3.
//! Effect: [Security] Play this card without battling and without paying its memory cost.
//!         [When Digivolving] Delete 1 of your opponent's Tamers.
//!         [On Deletion] Delete 1 of your opponent's Digimon.
//! Inherited: (none)
//! Security: [Security] Play this card without battling and without paying its memory cost.
//!
//! - effect[0] `[Security]`: play the revealed card to the field for free WITHOUT the §13-1-8-3
//!   security battle (`Op::PlayThisSecurityCard` — the no-battle variant; contrast
//!   `PlayThisSecurityCardEndOfBattle`, which fights first). Q1395: "without battling" = no security
//!   battle, the attacker is not deleted even if its DP is lower. Q1396: remaining ＜Sec A.+N＞ checks
//!   continue after (the engine's `security_check` loop continues — nothing special needed here).
//! - effect[1] `[When Digivolving]`: delete 1 opponent TAMER (`Filter` card_type Tamer, opponent
//!   side). Q1397: a Digimon that digivolved from a Tamer is a Digimon, not a Tamer — the
//!   Tamer-typed filter naturally excludes it.
//! - effect[2] `[On Deletion]` (self): delete 1 opponent Digimon (`Filter::opponent_digimon`).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt5_112::DELETE_DIGIMON;
use crate::decision::prompt::catalog::bt5_112::DELETE_TAMER;

// An opponent-side Tamer filter (the AND-only `Filter` has a `card_type` field).
fn opponent_tamer() -> Filter {
    Filter::opponent_digimon().card_type(Some(CardType::Tamer))
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    match ctx.pick_digimon_prompt(opponent_tamer(), false, &DELETE_TAMER)? {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::Delete { iid }])),
        None => Ok(Outcome::Nothing),
    }
}

fn on_deletion(ctx: &Ctx) -> RunResult {
    match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DELETE_DIGIMON)? {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::Delete { iid }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT5-112",
    name: "オメガモン ズワルトDEFEAT",
    card_type: CardType::Digimon,
    colors: &[Color::White],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(15),
    // Official "BlackPurple 3 from Lv.6" = a [Black] Lv.6 OR a [Purple] Lv.6 source (two
    // ALTERNATIVE single-colour lines, per BT3-112's `[red,black]`=OR convention) — NOT one source
    // that must be BOTH (`colors: &[Black, Purple]` in ONE req means AND).
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(6),
            cost: 3,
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
            colors: &[Color::Purple],
            level: Some(6),
            cost: 3,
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
    traits: &[crate::TypeTrait::HOLY_WARRIOR],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] Delete 1 of your opponent's Digimon.",
                "【消滅時】相手のデジモン1体を消滅させる。",
                "【消滅時】消滅對方1隻數碼寶貝。",
                "【消灭时】消灭对方的1只数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] Delete 1 of your opponent's Tamers.",
                "【進化時】相手のテイマー1体を消滅させる。",
                "【進化時】消滅對方1隻馴獸師。",
                "【进化时】消灭对方的1张驯兽师。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[0],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without battling and without paying its memory cost.",
                "【セキュリティ】バトルを行わずに、このカードをコストを支払わずに登場させる。",
                "【安全區】不進行對戰，此卡不需耗費消耗值即可登場。",
                "【安防】不进行战斗，不支付费用登场此卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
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
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TAMER: CardDef = CardDef {
        number: "T-TMR",
        name: "Sometamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static LV6: CardDef = CardDef {
        number: "T-L6",
        name: "Sixmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }
    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // box2: [When Digivolving] deletes an opponent Tamer.
    #[test]
    fn when_digivolving_deletes_opponent_tamer() {
        let reg = Registry::new(vec![&CARD, &LV6, &TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["T-L6"])); // the Lv.6 base
        g.players[0].hand = vec!["BT5-112".into()];
        g.players[1].battle.push(on_field(10, "T-TMR")); // an opponent Tamer
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![10]));
        }
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "opponent Tamer deleted"
        );
    }

    // box3: [On Deletion] deletes an opponent Digimon when this is deleted.
    #[test]
    fn on_deletion_deletes_opponent_digimon() {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(on_field(1, "BT5-112"));
        g.players[1].battle.push(on_field(10, "T-FOE"));
        // Delete BT5-112 directly via a tiny test option on p0? Simpler: simulate a 0-DP deletion by
        // an opponent Option. Use a colourless deleter.
        fn del(ctx: &Ctx) -> RunResult {
            let Some(t) = ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)? else {
                return Ok(crate::OutcomeData::Nothing);
            };
            Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                iid: ctx.game.test_reference(t),
            }]))
        }
        static DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Deleter",
            card_type: CardType::Option,
            colors: &[],
            play_cost: CardNumber::new(0),
            effects: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| del(ctx),
            })],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &FOE, &DELETER]);
        g.turn = 1; // p1's turn
        g.players[1].hand = vec!["T-DEL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // p1 deletes BT5-112 (iid 1); then BT5-112's [On Deletion] deletes p1's Digimon (10).
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "BT5-112 was deleted"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "[On Deletion] deleted opp Digimon"
        );
    }

    // box1: [Security] plays the card to the field WITHOUT a security battle (Q1395).
    #[test]
    fn security_plays_without_battling() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        // p0 attacks with a small (5000) Digimon; p1's security is Omnimon Zwart Defeat (13000).
        let mut atk = on_field(1, "T-FOE");
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        g.players[1].security = vec!["BT5-112".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        // box2 [When Digivolving] won't fire (this is a play, not a digivolve). The played card has
        // no [When Digivolving]/[On Play] decision; just resolve.
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        // The attacker is NOT deleted (no security battle, Q1395) and Omnimon Zwart Defeat entered.
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "attacker survived (no security battle)"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT5-112")),
            "the security card was played to the field"
        );
        assert!(
            !c.players[1].trash.iter().any(|x| x == "BT5-112"),
            "not trashed"
        );
    }
}
