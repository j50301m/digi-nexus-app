//! BT3-018 BlitzGreymon（ブリッツグレイモン） — Red Digimon, Lv.6, DP 12000, play cost 12, Mega, [Cyborg], Virus.
//! Digivolve: Red Lv.5: Cost 4 / Black Lv.5: Cost 4.
//!   (The card prints TWO separate Digivolve Cost circles, red and black, on its left edge; the
//!   card list folds them into one "RedBlack 4 from Lv.5" cell. Either way §4-24 makes them two
//!   independent OR lines. The `_P1` face lists only the red one.)
//! Effect: ＜Piercing＞ (When this Digimon attacks and deletes an opponent's Digimon and survives
//!         the battle, it performs any security checks it normally would.)
//!         [When Digivolving] Trigger ＜De-Digivolve 2＞ on 1 of your opponent's Digimon. (Trash up
//!         to 2 cards from the top of one of your opponent's Digimon. If it has no digivolution
//!         cards, or becomes a level 3 Digimon, you can't trash any more cards.)
//! Inherited: (none)
//! Security: (none)
//!
//! - printed ＜Piercing＞ icon (`properties: &[Property::Piercing]`, §16-7).
//! - `[When Digivolving]` ＜De-Digivolve 2＞ (§16-12, ST5-15 idiom) on 1 mandatory opponent target
//!   (`pick_digimon` → `Op::DeDigivolve{max:2}`, which trashes up to 2 top digivolution cards and
//!   stops at a level-3-or-lower top). No candidate ⇒ no prompt.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt3_018::DEDIGI_PICK;

fn when_digivolving_de_digivolve(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGI_PICK)? {
            Some(iid) => Outcome::Sequence(vec![Op::DeDigivolve { iid, max: 2 }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT3-018",
    name: "ブリッツグレイモン",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CYBORG],
    properties: &[Property::Piercing],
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
            "[When Digivolving] Trigger ＜De-Digivolve 2＞ on 1 of your opponent's Digimon. (Trash up to 2 cards from the top of one of your opponent's Digimon. If it has no digivolution cards, or becomes a level 3 Digimon, you can't trash any more cards.)",
            "【進化時】相手のデジモン1体を≪退化2≫（相手のデジモンに重ねられたカードを、上から2枚まで破棄する。進化元がなくなるか、Lv.3のデジモンになったらそれ以上破棄できない）する。",
            "【進化時】將對方1隻數碼寶貝《退化2》（從最上面開始廢除對方至多2張疊在數碼寶貝上的卡片。若進化元消失，或成為Lv.3的數碼寶貝就無法繼續廢除）。",
            "【进化时】将对方的1只数码宝贝《退化2》（丢弃重叠在对方数码宝贝最上方的最多2张卡牌。若已无任何进化源，或数码宝贝达到Lv.3则不再丢弃）。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving_de_digivolve(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // The red Lv.5 BlitzGreymon digivolves from.
    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static LV3: CardDef = CardDef {
        number: "T-LV3",
        name: "Lv3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static LV4: CardDef = CardDef {
        number: "T-LV4",
        name: "Lv4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static LV5: CardDef = CardDef {
        number: "T-LV5",
        name: "Lv5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-F",
        name: "Filler",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // A black Lv.5 source (the second printed Digivolve Cost circle).
    static BLACK5: CardDef = CardDef {
        number: "T-BLK5",
        name: "Blackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    // The card prints a red circle AND a black circle; the engine file only ever carried the red
    // one, so a black Lv.5 was refused a digivolution the card allows. Delete the black
    // `DigivolveReq` to fail.
    #[test]
    fn a_black_lv5_may_ride_the_second_printed_cost_circle() {
        let reg = Registry::new(vec![&CARD, &BASE, &BLACK5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(stack_of(1, &["T-BLK5"]));
        g.players[0].battle.push(stack_of(2, &["T-BASE"]));
        g.players[0].hand = vec!["BT3-018".into()];
        g.players[0].deck = vec!["T-BLK5".into()]; // §8-1-3 bonus draw source
        let legal = legal_actions(&g, &reg).expect("board query settles");
        assert!(
            legal.contains(&Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            "the printed black Lv.5 cost-4 line is a legal source"
        );
        assert!(
            legal.contains(&Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 2,
            }),
            "the red line still works — the two circles are independent OR lines (§4-24)"
        );
        // Both circles print cost 4, so the black one is not a cheaper back door either.
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::Idle);
        assert_eq!(before - e.committed().memory, 4, "cost 4 paid");
    }

    // [When Digivolving]: ＜De-Digivolve 2＞ trashes the top 2 digivolution cards of the chosen
    // opponent (a Lv.5 stack of 3 → Lv.3 top).
    #[test]
    fn when_digivolving_de_digivolves_two() {
        let reg = Registry::new(vec![&CARD, &BASE, &LV3, &LV4, &LV5, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 12;
        g.next_iid = 30;
        g.players[0].battle.push(stack_of(1, &["T-BASE"]));
        g.players[0].hand = vec!["BT3-018".into()];
        g.players[0].deck = vec!["T-F".into()]; // §8-1-3 bonus draw source
        // Opponent Lv.5 with 3 cards: bottom→top T-LV3, T-LV4, T-LV5.
        g.players[1]
            .battle
            .push(stack_of(2, &["T-LV3", "T-LV4", "T-LV5"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            target: 1,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                // §16-12: declare the full peel (what the engine used to do on its own).
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("still in play");
        assert_eq!(
            opp.stack_top().map(String::as_str),
            Some("T-LV3"),
            "now a Lv.3 top"
        );
        assert_eq!(opp.stack().len(), 1, "the top 2 were trashed");
    }
}
