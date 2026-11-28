//! BT2-021 Veemon（ブイモン） — Blue Lv.3 Digimon, DP 2000, play cost 3, Rookie, [Mini Dragon], Free.
//! Digivolve: Lv.2 Blue, cost 0.
//! Effect: (none)
//! Inherited: [Your Turn][Once Per Turn] When this Digimon becomes unsuspended during your main
//!            phase, trigger ＜Draw 1＞. (Draw 1 card from your deck.)
//! Security: (none)

use crate::cards::prelude::*;

fn on_unsuspend_draw(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if ctx.game.turn() != ctx.controller || ctx.game.phase() != Phase::Main {
        return Ok(Outcome::Nothing); // "[Your Turn] … during your main phase"
    }
    let Event::Unsuspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|member| member.iid == me) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT2-021",
    name: "ブイモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Blue],
    attribute: Attribute::Free,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(2),
        cost: 0,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::MINI_DRAGON],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn][Once Per Turn]",
            "【自分のターン】［ターンに1回］",
            "【我方回合】［每回合1次］",
            "【我方的回合】［每回合1次］",
        )),
        text: PromptText::new(
            "[Your Turn][Once Per Turn] When this Digimon becomes unsuspended during your main phase, trigger ＜Draw 1＞. (Draw 1 card from your deck.)",
            "【自分のターン】［ターンに1回］このデジモンがメインフェイズでアクティブになったとき、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
            "【我方回合】［每回合1次］此數碼寶貝在主要階段為活動狀態時，《1抽》（從我方的卡組中抽取1張卡片）。",
            "【我方的回合】［每回合1次］当此数码宝贝在主要阶段中转换为活跃状态时，《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenUnsuspended,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| on_unsuspend_draw(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static UNSUSPENDER: CardDef = CardDef {
        number: "T-UNS",
        name: "Unsmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let t = ctx.pick_digimon(crate::FilterData::any_digimon(), false)?;
                    Ok(match t {
                        Some(iid) => crate::OutcomeData::Sequence(vec![crate::OpData::Unsuspend {
                            iid: ctx.game.test_reference(iid),
                        }]),
                        None => crate::OutcomeData::Nothing,
                    })
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn draws_one_on_unsuspend_during_main() {
        let reg = Registry::new(vec![&CARD, &TOP, &UNSUSPENDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].deck = vec!["T-TOP".into(), "T-TOP".into()];
        g.players[0].battle = vec![
            inst(1, &["BT2-021", "T-TOP"], true), // carrier under a Lv.4 top, suspended
            inst(2, &["T-UNS"], false),
        ];
        let before = e_hand_len(&g);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![1]));
        }
        assert_eq!(e.committed().players[0].hand.len(), before + 1); // drew 1
    }

    fn e_hand_len(g: &Game) -> usize {
        g.players[0].hand.len()
    }
}
