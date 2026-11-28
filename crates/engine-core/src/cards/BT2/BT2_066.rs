//! BT2-066 Machinedramon（ムゲンドラモン） — Black Digimon, Lv.6, DP 11000, cost 12, [Machine].
//! Effect: ＜Blocker＞ (When an opponent's Digimon attacks, you may suspend this Digimon to force
//!         the opponent to attack it instead.)
//!         [On Play] Trigger ＜De-Digivolve 2＞ on 2 of your opponent's Digimon. (Trash up to 2
//!         cards from the top of one of your opponent's Digimon. If it has no digivolution cards,
//!         or becomes a level 3 Digimon, you can't trash any more cards.)
//! Inherited: (none)
//! Security: (none)
//!
//! References: §16-12, §16-5.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt2_066::FIRST_PICK;
use crate::decision::prompt::catalog::bt2_066::SECOND_PICK;

fn on_play(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    // First target (mandatory if any opponent Digimon exists).
    let first = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &FIRST_PICK)?;
    if let Some(iid) = first.clone() {
        ops.push(Op::DeDigivolve { iid, max: 2 });
    }
    // Second target = a DIFFERENT opponent Digimon (build the candidate list excluding `first`).
    let remaining: Vec<Iid> = ctx
        .all_digimons(Filter::opponent_digimon())
        .into_iter()
        .filter(|iid| Some(iid) != first.as_ref())
        .collect();
    if !remaining.is_empty() {
        let chosen = ctx.pick_from_iids_prompt(remaining, 1, 1, &SECOND_PICK)?;
        if let Some(iid) = chosen.first().cloned() {
            ops.push(Op::DeDigivolve { iid, max: 2 });
        }
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT2-066",
    name: "ムゲンドラモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Virus,
    form: Form::Mega,
    colors: &[Color::Black],
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(5),
        cost: 4,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::MACHINE],
    properties: &[Property::Blocker],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Trigger ＜De-Digivolve 2＞ on 2 of your opponent's Digimon. (Trash up to 2 cards from the top of one of your opponent's Digimon. If it has no digivolution cards, or becomes a level 3 Digimon, you can't trash any more cards.)",
                "【登場時】相手のデジモン2体を≪退化2≫（相手のデジモンに重ねられたカードを、上から2枚まで破棄する。進化元がなくなるか、Lv.3のデジモンになったらそれ以上破棄できない）する。",
                "【登場時】將對方2隻數碼寶貝《退化2》（從最上面開始廢除對方至多2張疊在數碼寶貝上的卡片。若進化元消失，或成為Lv.3的數碼寶貝就無法繼續廢除）。",
                "【登场时】将对方的2只数码宝贝《退化2》（丢弃重叠在对方数码宝贝最上方的最多2张卡牌。若已无任何进化源，或数码宝贝达到Lv.3则不再丢弃）",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Property(0)],
            id: "upper-passive",
            registrations: &[],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "＜Blocker＞ (When an opponent's Digimon attacks, you may suspend this Digimon to force the opponent to attack it instead.)",
                "≪ブロッカー≫（相手のデジモンがアタックしたとき、このデジモンがアクティブ状態ならレストさせることでアタックの対象をこのデジモンにする）",
                "《格擋》（對方的數碼寶貝攻擊時，此數碼寶貝若處於活動狀態可使其休息，將攻擊對象變為此數碼寶貝）",
                "《阻挡者》（当对方的数码宝贝进行攻击时，可将处于活跃状态的此数码宝贝转换为休息状态，并将对方的攻击目标转换为此数码宝贝）",
            ),
        },
    ],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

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
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn on_play_dedigivolves_two_opponents() {
        let reg = Registry::new(vec![&CARD, &LV3, &LV4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 12;
        g.players[0].hand = vec!["BT2-066".into()];
        // Two opponent Digimon, each a Lv.4 over Lv.3 ⇒ ＜De-Digivolve 2＞ strips back to the Lv.3.
        g.players[1].battle.push(stack_of(10, &["T-LV3", "T-LV4"]));
        g.players[1].battle.push(stack_of(11, &["T-LV3", "T-LV4"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![10])),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![11])), StepResult::Idle);
        let c = e.committed();
        let a = c.players[1].battle.iter().find(|i| i.iid == 10).expect("a");
        let b = c.players[1].battle.iter().find(|i| i.iid == 11).expect("b");
        assert_eq!(a.stack_top().map(String::as_str), Some("T-LV3"));
        assert_eq!(b.stack_top().map(String::as_str), Some("T-LV3"));
    }
}
