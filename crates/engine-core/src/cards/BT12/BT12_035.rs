//! BT12-035 Ekakimon（エカキモン） — Digimon / Yellow / Lv.3 / DP 1000 / play 3
//! digivolve: Yellow Lv.2: cost 0 · [Special Digivolution Condition] [Digivolve] 0 from Lv.2 w/＜Save＞ in text
//! Form: Rookie · Attribute: Data · Traits: [Mutant]
//! [Effect] [Special Digivolution Condition] [Digivolve] 0 from Lv.2 w/＜Save＞ in text
//! [Inherited] [When Attacking][Once Per Turn] If this Digimon has ＜Save＞ in its text, 1 of your
//!             opponent's Digimon gets -2000 DP for the turn.
//! [Security] (none)
//!
//! References: §4-23-1, §4-23-2, §4-23-3.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt12_035::MINUS_PICK;

/// "If this Digimon has ＜Save＞ in its text" — §4-23-2: its TOP card's own print. Ekakimon does
/// not print ＜Save＞ itself, so this depends on whichever card is standing on top.
fn carrier_prints_save(ctx: &Ctx) -> bool {
    ctx.self_iid.clone().is_some_and(|me| {
        crate::card_query::catalog::bt12_035::SAVE_TEXT.matches_top(ctx.game, ctx.registry, me)
    })
}

fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    if !carrier_prints_save(ctx) {
        return Ok(Outcome::Nothing);
    }
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &MINUS_PICK)? {
            Some(iid) => Outcome::Sequence(vec![Op::ModifyDp {
                iid,
                delta: -2000,
                duration: Duration::ThisTurn,
            }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT12-035",
    name: "エカキモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Digivolve] 0 from Lv.2 w/＜Save＞ in text (§4-23, colour-agnostic).
        DigivolveReq {
            level: Some(2),
            cost: 0,
            prints_save: true,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MUTANT],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking][Once Per Turn]",
            "【アタック時】[ターンに1回]",
            "【攻擊時】［每回合1次］",
            "【攻击时】[每回合1次]",
        )),
        text: PromptText::new(
            "[When Attacking][Once Per Turn] If this Digimon has ＜Save＞ in its text, 1 of your opponent's Digimon gets -2000 DP for the turn.",
            "【アタック時】[ターンに1回]このデジモンに≪セーブ≫の記述があるとき、このターンの間、相手のデジモン1体をDP-2000。",
            "【攻擊時】［每回合1次］此數碼寶貝有記載《儲存》時，在這個回合，對方1隻數碼寶貝的DP值-2000。",
            "【攻击时】[每回合1次]当此数码宝贝记述有《保存》时，本回合中，对方1只数码宝贝的DP-2000。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| inherited_when_attacking(ctx),
        },
    )],
    prints_save: true,
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {

    /// A top whose OWN 【消滅時】≪セーブ≫ is printed in its main box. §4-23-3: it has ＜Save＞ in
    /// its text even while nothing can make that box act.
    static SAVE_IN_TEXT_TOP: CardDef = CardDef {
        number: "T-SAVETOP",
        name: "Savetopmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        prints_save: true,
        ..CardDef::EMPTY
    };
    /// A top whose ＜Save＞ is printed only in its OWN inherited box — the case §4-23-3 names.
    /// The engine keeps ONE `prints_save` flag per card, so at this level it is the same fact as
    /// [`SAVE_TOP`]; both are here because the rule lists them separately.
    static SAVE_TOP_INHERITED: CardDef = CardDef {
        number: "T-SAVEINH",
        name: "Saveinhmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        prints_save: true,
        ..CardDef::EMPTY
    };
    /// A top that prints no ＜Save＞ anywhere.
    static NO_SAVE_TOP: CardDef = CardDef {
        number: "T-NOSAVE",
        name: "Nosavemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    /// The opponent this attack has to have in front of it.
    static SAVE_FOE: CardDef = CardDef {
        number: "T-SAVEFOE",
        name: "Savefoemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    use super::*;

    static EGG_SAVE: CardDef = CardDef {
        number: "T-ES",
        name: "SaveEgg",
        card_type: CardType::DigiEgg,
        colors: &[Color::Yellow],
        form: Form::InTraining,
        level: CardNumber::new(2),
        prints_save: true,
        ..CardDef::EMPTY
    };
    static EGG_PLAIN: CardDef = CardDef {
        number: "T-EP",
        name: "PlainEgg",
        card_type: CardType::DigiEgg,
        colors: &[Color::Yellow],
        form: Form::InTraining,
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A ＜Save＞-text Lv.3 carrier (so "this Digimon has ＜Save＞" reads true when it tops Ekakimon).
    static SAVE_TOP: CardDef = CardDef {
        number: "T-STOP",
        name: "Savetopmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        prints_save: true,
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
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

    #[test]
    fn prints_save_true_from_its_own_requirement_line() {
        // §4-23-1: the icon is printed on this card's own requirement line.
        assert!(crate::TextRef::test_family(crate::TextFamily::Save).matches(&CARD));
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.prints_save && r.level == Some(2) && r.cost == 0)
        );
    }

    // Special digivolution: a Lv.2 ＜Save＞-text egg accepts the special "from Lv.2 w/Save" line (cost 0).
    #[test]
    fn special_digivolve_from_save_lv2() {
        let reg = Registry::new(vec![&CARD, &EGG_SAVE, &EGG_PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-ES"])); // a Lv.2 ＜Save＞-text source
        g.players[0].hand = vec!["BT12-035".into()];
        g.players[0].deck = vec!["T-EP".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let stacked = e.committed().players[0].battle.iter().find(|i| i.iid == 1);
        assert_eq!(
            stacked.and_then(|i| i.stack_top()).map(String::as_str),
            Some("BT12-035"),
            "digivolved via the from-Save line"
        );
    }

    // inherited [When Attacking]: a ＜Save＞-text carrier (SAVE_TOP) over a buried Ekakimon → 1 opp -2000.
    #[test]
    fn inherited_when_attacking_minus_2000_when_carrier_prints_save() {
        let reg = Registry::new(vec![&CARD, &SAVE_TOP, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        // Ekakimon is buried; SAVE_TOP (prints_save) is the carrier → "this Digimon has Save".
        g.players[0].battle.push(inst(1, &["BT12-035", "T-STOP"]));
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        g.players[1].security = vec!["T-OPP".into()]; // a security card so the player attack resolves
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 10),
            3000,
            "5000 base − 2000"
        );
    }

    // inherited gate: a carrier WITHOUT ＜Save＞ text → the inherited box does nothing.
    #[test]
    fn inherited_silent_without_save_carrier() {
        static PLAIN_TOP: CardDef = CardDef {
            number: "T-PTOP",
            name: "Plaintopmon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &PLAIN_TOP, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT12-035", "T-PTOP"])); // non-Save carrier
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        g.players[1].security = vec!["T-OPP".into()]; // a security card so the player attack resolves
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 10),
            5000,
            "no -2000 (carrier has no Save)"
        );
    }
    /// §4-23-2: "this Digimon has ＜Save＞ in its text" is its TOP card's own print. The ＜Save＞
    /// on a buried digivolution card is that card's; the top's own — whether printed in its main
    /// box or in its own inherited box (§4-23-3) — is the Digimon's.
    #[test]
    fn the_carriers_top_decides_whether_it_has_save_in_its_text() {
        let fired = |top: &str| {
            let reg = Registry::new(vec![
                &CARD,
                &SAVE_IN_TEXT_TOP,
                &SAVE_TOP_INHERITED,
                &NO_SAVE_TOP,
                &SAVE_FOE,
            ]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 3;
            g.memory = 5;
            g.next_iid = 30;
            g.players[0].battle.push(Instance::new(
                1,
                vec![
                    "T-SAVETOP".to_string(),
                    "BT12-035".to_string(),
                    top.to_string(),
                ],
            ));
            g.players[1]
                .battle
                .push(Instance::new(10, vec!["T-SAVEFOE".to_string()]));
            g.players[0].deck = vec!["T-NOSAVE".into(); 5];
            g.players[1].deck = vec!["T-SAVEFOE".into(); 5];
            g.players[1].security = vec!["T-SAVEFOE".into(); 3];
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            });
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 20 {
                guard += 1;
                let kind = e
                    .decision()
                    .expect("decision")
                    .kind
                    .selection_kind()
                    .clone();
                let answer = match kind {
                    DecisionKind::ChooseDigimon { options, .. } => {
                        Answer::Iids(options.first().copied().into_iter().collect())
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        Answer::Number(options.len() as i32)
                    }
                    _ => Answer::Bool(true),
                };
                r = e.answer_choice(answer);
            }
            let c = e.committed();
            crate::effective_dp(c, &reg, 10) < 4000
        };
        assert!(
            !fired("T-NOSAVE"),
            "a ＜Save＞ printer is buried under it, and that is the buried card's text"
        );
        assert!(fired("T-SAVETOP"), "the top prints ＜Save＞ in its own box");
        assert!(
            fired("T-SAVEINH"),
            "and in its own inherited box (§4-23-3) counts too"
        );
    }
}
