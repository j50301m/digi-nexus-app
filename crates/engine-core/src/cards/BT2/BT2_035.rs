//! BT2-035 GeoGreymon（ジオグレイモン） — Yellow Digimon, Lv.4, DP 4000, play cost 4, Champion, [Dinosaur], Vaccine.
//! Digivolve: Yellow Lv.3: Cost 2.
//! Effect: (none)
//! Inherited: [When Attacking] If you have 3 or more yellow Tamers in play, 1 of your opponent's
//!            Digimon gets -2000 DP for the turn.
//! Security: (none)
//!
//! The single inherited box (`When::WhenAttacking`, `ActiveAt::Inherited`): fires when the host
//! attacks. Gated on ≥3 yellow Tamers in play; then a labeled mandatory pick of 1 opponent Digimon
//! → `Op::ModifyDp{delta:-2000, ThisTurn}`. A Tamer sits in the battle area (count its top card).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt2_035::DEBUFF_PICK;

/// How many yellow Tamers `player` controls in the battle area.
fn yellow_tamers<'registry>(
    game: Board<'_>,
    registry: impl RegistryRead<'registry>,
    player: Pid,
) -> usize {
    let registry = registry.read_registry();

    game.battle(player)
        .filter(|inst| {
            top_card_def(game, registry, inst.iid())
                .is_some_and(|d| d.is_tamer() && d.has_color(Color::Yellow))
        })
        .count()
}

fn when_attacking_debuff(ctx: &Ctx) -> RunResult {
    if yellow_tamers(ctx.game, ctx.registry, ctx.controller) < 3 {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: target,
        delta: -2000,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT2-035",
    name: "ジオグレイモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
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
    traits: &[crate::TypeTrait::DINOSAUR],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] If you have 3 or more yellow Tamers in play, 1 of your opponent's Digimon gets -2000 DP for the turn.",
            "【アタック時】黄の自分のテイマーが3体以上いるとき、このターンの間、相手のデジモン1体のDPを-2000する。",
            "【攻擊時】場上存在我方黃色馴獸師3隻以上時，在這個回合，對方1隻數碼寶貝的DP值-2000。",
            "【攻击时】当我方场上存在3张或更多的黄色驯兽师时，本回合中，对方1只数码宝贝的DP-2000。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_attacking_debuff(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static YTAMER: CardDef = CardDef {
        number: "T-YTMR",
        name: "Yellowmon Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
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

    // The -2000 lands on a chosen opponent Digimon for the turn (observed on a bystander so the
    // battle deletion doesn't obscure the buff).
    #[test]
    fn debuff_lands_on_chosen_digimon_with_three_yellow_tamers() {
        let reg = Registry::new(vec![&CARD, &HOST, &YTAMER, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT2-035", "T-HOST"]));
        g.players[0].battle.push(stack_of(3, &["T-YTMR"]));
        g.players[0].battle.push(stack_of(4, &["T-YTMR"]));
        g.players[0].battle.push(stack_of(5, &["T-YTMR"]));
        g.players[1].battle.push({
            let mut i = stack_of(2, &["T-OPP"]); // the attack target
            i.suspended = true;
            i
        });
        g.players[1].battle.push(stack_of(6, &["T-OPP"])); // a bystander to debuff
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(2),
            }),
            StepResult::AwaitDecision
        );
        // Debuff the BYSTANDER (iid 6), not the battle target.
        assert_eq!(e.answer_choice(Answer::Iids(vec![6])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 6),
            3000,
            "5000 − 2000 = 3000 this turn"
        );
    }

    static RTAMER: CardDef = CardDef {
        number: "T-RTMR",
        name: "Redmon Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // Regression: the third "yellow Tamer" is counted by its CURRENT colour — a
    // printed-red Tamer an effect made yellow (§2-2 gained colour, Q1728) completes the three and
    // the -2000 is offered. (The printed read counted 2 and asked nothing.)
    #[test]
    fn debuff_offered_when_the_third_tamer_is_yellow_only_by_effect() {
        let reg = Registry::new(vec![&CARD, &HOST, &YTAMER, &RTAMER, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT2-035", "T-HOST"]));
        g.players[0].battle.push(stack_of(3, &["T-YTMR"]));
        g.players[0].battle.push(stack_of(4, &["T-YTMR"]));
        let mut third = stack_of(5, &["T-RTMR"]); // printed RED
        third.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Yellow),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(third);
        g.players[1].battle.push({
            let mut i = stack_of(2, &["T-OPP"]);
            i.suspended = true;
            i
        });
        g.players[1].battle.push(stack_of(6, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(2),
            },
            &[Answer::Iids(vec![6])],
        );
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 6),
            3000,
            "the third Tamer is yellow NOW, so the -2000 landed"
        );
    }

    #[test]
    fn no_debuff_with_fewer_than_three_yellow_tamers() {
        let reg = Registry::new(vec![&CARD, &HOST, &YTAMER, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT2-035", "T-HOST"]));
        g.players[0].battle.push(stack_of(3, &["T-YTMR"]));
        g.players[0].battle.push(stack_of(4, &["T-YTMR"])); // only 2
        g.players[1].battle.push({
            let mut i = stack_of(2, &["T-OPP"]);
            i.suspended = true;
            i
        });
        let mut e = Engine::new(g, &reg);
        // No pick at all — the gate fails, the attack resolves with no decision.
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(2),
            }),
            StepResult::Idle
        );
    }
}
