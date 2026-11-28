//! BT4-041 Meicoomon（メイクーモン） — Yellow Digimon, Lv.4, DP 4000, play cost 5, Champion, [Unknown], Unknown attribute.
//! Digivolve: cost 2 from a Lv.3 Yellow.
//! Effect: [On Play] If you have 3 or fewer security cards, 1 of your opponent's Digimon gets -4000 DP for the turn.
//! Inherited: (none)
//! Security: (none)
//!
//! `[On Play]` with a security-count gate read at trigger time; the -4000 is a one-turn
//! `Op::ModifyDp { duration: ThisTurn }` (§15-12) on a chosen opponent Digimon. A §17 rule
//! check then deletes the target if this brought it to 0 DP. No candidate / over the security
//! threshold ⇒ nothing.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt4_041::DEBUFF_PICK;

pub static CARD: CardDef = CardDef {
    number: "BT4-041",
    name: "メイクーモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Unknown,
    colors: &[Color::Yellow],
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(3),
        cost: 2,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::UNKNOWN],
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
            "[On Play] If you have 3 or fewer security cards, 1 of your opponent's Digimon gets -4000 DP for the turn.",
            "【登場時】自分のセキュリティが3枚以下のとき、このターンの間、相手のデジモン1体のDPを-4000する。",
            "【登場時】我方安全區有3張卡片以下時，在這個回合，對方1隻數碼寶貝的DP值-4000。",
            "【登场时】当我方持有的安防卡牌不多于3张时，本回合中，对方1只数码宝贝的DP-4000。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                // "If you have 3 or fewer security cards" — a §15-8-4 gate read at trigger time.
                if ctx.game.security_len(ctx.controller) > 3 {
                    return Ok(Outcome::Nothing);
                }
                let Some(target) =
                    ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)?
                else {
                    return Ok(Outcome::Nothing);
                };
                Ok(Outcome::Sequence(vec![Op::ModifyDp {
                    iid: target,
                    delta: -4000,
                    duration: Duration::ThisTurn,
                }]))
            },
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE: CardDef = CardDef {
        number: "T-Y3",
        name: "Yellow3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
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

    fn setup(security: usize) -> (Registry, Game) {
        let reg = Registry::new(vec![&CARD, &BASE, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].hand = vec!["BT4-041".into()];
        g.players[0].security = vec!["T-OPP".into(); security];
        g.players[1].battle.push(on_field(10, "T-OPP")); // 5000 opp Digimon
        (reg, g)
    }

    #[test]
    fn debuffs_opponent_when_three_or_fewer_security() {
        let (reg, g) = setup(3);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        // 5000 − 4000 = 1000 effective DP (survives).
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 10),
            1000,
            "opponent Digimon got -4000 DP"
        );
    }

    #[test]
    fn no_debuff_with_four_security() {
        let (reg, g) = setup(4);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 10),
            5000,
            "over the security threshold ⇒ no debuff"
        );
    }
}
