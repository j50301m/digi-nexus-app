//! BT8-022 SnowAgumon（ユキアグモン） — Blue Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Dinosaur], Vaccine.
//! Digivolve: Blue Lv.2: Cost 0.
//! Effect: [On Play] Trash the top digivolution card of 1 of your opponent's Digimon.
//! Inherited: (none)
//! Security: (none)
//!
//! `[On Play]`: a MANDATORY 1-target pick over ANY opponent Digimon → trash its TOP digivolution
//! card (`Op::TrashTopDigivolution { count: 1 }`, the BT2-025 / ST21-03 pattern). §1-3-2
//! do-what-you-can: a target with 0 digivolution cards is still a legal pick (the op trashes
//! nothing from a 1-card stack); only an opponent with NO Digimon at all skips the box.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt8_022::TRASH_TARGET;

fn on_play_trash_top(ctx: &Ctx) -> RunResult {
    let target = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &TRASH_TARGET)?;
    Ok(Outcome::Sequence(
        target
            .into_iter()
            .map(|iid| Op::TrashTopDigivolution { iid, count: 1 })
            .collect(),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT8-022",
    name: "ユキアグモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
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
    traits: &[crate::TypeTrait::DINOSAUR],
    effect_texts: &[EffectText {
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
            "[On Play] Trash the top digivolution card of 1 of your opponent's Digimon.",
            "【登場時】相手のデジモン1体の進化元を、上から1枚破棄する。",
            "【登場時】從最上面廢除對方1隻數碼寶貝的進化元卡1張。",
            "【登场时】丢弃对方1只数码宝贝最上方的1张进化源。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play_trash_top(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // An opponent Digimon WITH a digivolution card (so the top under-card can be trashed).
    static OPP_TOP: CardDef = CardDef {
        number: "T-OTOP",
        name: "Otopmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP_UNDER: CardDef = CardDef {
        number: "T-OUND",
        name: "Oundmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn on_play_trashes_opp_top_dig_card() {
        // Play SnowAgumon; its [On Play] trashes the opponent's TOP digivolution card (the card
        // directly under the active top — here OPP_TOP rides over OPP_UNDER, so OPP_UNDER is the
        // only under-card and it is the bottom; with a single under-card top==bottom).
        let reg = Registry::new(vec![&CARD, &OPP_TOP, &OPP_UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 10;
        g.players[0].hand = vec!["BT8-022".into()];
        // 2 under-cards so "top digivolution card" is unambiguously the upper one (OPP_MID).
        g.players[1]
            .battle
            .push(stack_of(2, &["T-OUND", "T-OUND", "T-OTOP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![2]));
        }
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("target survives");
        // One under-card removed (top of the under-stack), leaving 1 under + the top.
        assert_eq!(opp.stack().len(), 2, "top digivolution card trashed");
        assert_eq!(opp.stack_top().map(String::as_str), Some("T-OTOP"));
        assert!(
            c.players[1]
                .trash
                .iter()
                .any(|card| card.number() == &"T-OUND".to_string())
        );
    }
}
