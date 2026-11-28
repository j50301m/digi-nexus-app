//! BT4-044 HippoGryphonmon（ヒポグリフォモン） — Yellow Digimon, Lv.5, DP 6000, play cost 6, Ultimate, [Mythical Beast], Data.
//! Digivolve: cost 3 from a Lv.4 Yellow.
//! Effect: [When Attacking] If you have 3 or fewer security cards, 1 of your opponent's Digimon
//!         gets -3000 DP for the turn.
//! Inherited: (none)
//! Security: (none)
//!
//! `[When Attacking]` self-trigger with a security-count gate read at trigger time; the -3000 is
//! a one-turn `Op::ModifyDp { duration: ThisTurn }` (§15-12) on a chosen opponent Digimon (a §17
//! rule check then deletes it if it hits 0 DP). Over the threshold / no candidate ⇒ nothing.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt4_044::DEBUFF_PICK;

pub static CARD: CardDef = CardDef {
    number: "BT4-044",
    name: "ヒポグリフォモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(4),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::MYTHICAL_BEAST],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] If you have 3 or fewer security cards, 1 of your opponent's Digimon gets -3000 DP for the turn.",
            "【アタック時】自分のセキュリティが3枚以下のとき、このターンの間、相手のデジモン1体のDPを-3000する。",
            "【攻擊時】我方安全區有3張卡片以下時，在這個回合，對方1隻數碼寶貝的DP值-3000。",
            "【攻击时】当我方持有的安防卡牌不多于3张时，本回合中，对方1只数码宝贝的DP-3000。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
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
                    delta: -3000,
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
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(on_field(1, "BT4-044"));
        g.players[0].security = vec!["T-OPP".into(); security];
        g.players[1].battle.push(on_field(10, "T-OPP")); // 5000 opp Digimon
        (reg, g)
    }

    #[test]
    fn debuffs_when_three_or_fewer_security() {
        let (reg, g) = setup(3);
        let mut e = Engine::new(g, &reg);
        // Attack the player; the [When Attacking] fires.
        let r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 10),
            2000,
            "opponent Digimon got -3000 DP"
        );
    }

    #[test]
    fn no_debuff_with_four_security() {
        let (reg, g) = setup(4);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::Idle
        );
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 10),
            5000,
            "over the threshold ⇒ no debuff"
        );
    }
}
