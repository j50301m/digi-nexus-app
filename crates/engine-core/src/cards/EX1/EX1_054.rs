//! EX1-054 Boltmon（ボルトモン） — Digimon / Black / Lv.6 / DP 12000 / play 12 / Mega / Data / [Cyborg].
//! Digivolve: Black Lv.5: Cost 4.
//! [Effect]
//!   ＜Reboot＞ (Unsuspend this Digimon during your opponent's unsuspend phase.)
//!   [When Digivolving] ＜De-Digivolve 1＞ 1 of your opponent's Digimon. (Trash 1 card from the top of
//!     one of your opponent's Digimon. If it has no digivolution cards, or becomes a level 3 Digimon,
//!     you can't trash any more cards.)
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: (no official Q&A)
//!
//! - ＜Reboot＞ = printed icon `Property::Reboot` (§16-11 — unsuspend during the opponent's unsuspend
//!   phase, engine-handled).
//! - `[When Digivolving]` (`When::WhenDigivolving`, self-trigger): ＜De-Digivolve 1＞ 1 of your
//!   opponent's Digimon (`Op::DeDigivolve { max: 1 }`, the BT20-078 idiom). Mandatory if a target
//!   exists; no "may".

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex1_054::DEDIGI_PICK;

/// `[When Digivolving]`: ＜De-Digivolve 1＞ 1 of your opponent's Digimon.
fn when_digivolving_dedigivolve(ctx: &Ctx) -> RunResult {
    match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGI_PICK)? {
        Some(target) => Ok(Outcome::Sequence(vec![Op::DeDigivolve {
            iid: target,
            max: 1,
        }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "EX1-054",
    name: "ボルトモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(5),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::CYBORG],
    properties: &[Property::Reboot],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] ＜De-Digivolve 1＞ 1 of your opponent's Digimon. (Trash 1 card from the top of one of your opponent's Digimon. If it has no digivolution cards, or becomes a level 3 Digimon, you can't trash any more cards.)",
            "【進化時】相手のデジモン1体を≪退化1≫（相手のデジモンに重ねられたカードを、上から1枚破棄する。進化元がなくなるか、Lv.3のデジモンになったらそれ以上破棄できない）する。",
            "【進化時】將對方1隻數碼寶貝《退化1》（從最上面開始廢除1張對方疊在數碼寶貝上的卡片。若進化元消失，或成為Lv.3的數碼寶貝就無法再廢除）。",
            "【进化时】将对方的1只数码宝贝《退化1》（丢弃重叠在对方数码宝贝最上方的1张卡牌。若已无任何进化源，或数码宝贝达到Lv.3则不再丢弃）。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving_dedigivolve(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.5 base to digivolve Boltmon from.
    static BASE5: CardDef = CardDef {
        number: "T-B5",
        name: "Base5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP_TOP: CardDef = CardDef {
        number: "T-OTOP",
        name: "OppTopmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_UNDER: CardDef = CardDef {
        number: "T-OUND",
        name: "OppUndermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: digivolve into Boltmon → ＜De-Digivolve 1＞ trims the opponent's stack top.
    #[test]
    fn when_digivolving_dedigivolves_opponent() {
        let reg = Registry::new(vec![&CARD, &BASE5, &OPP_TOP, &OPP_UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-B5"])); // the Lv.5 source
        g.players[0].hand = vec!["EX1-054".into()];
        g.players[0].deck = vec!["T-B5".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-OUND", "T-OTOP"])); // 2-card stack
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX1-054")),
            "digivolved into Boltmon"
        );
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("opp Digimon survives");
        assert_eq!(
            opp.stack(),
            vec!["T-OUND".to_string()],
            "＜De-Digivolve 1＞ trashed the top card"
        );
    }
}
