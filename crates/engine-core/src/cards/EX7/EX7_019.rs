//! EX7-019 Sorcermon（ソーサリモン） — Blue Digimon, Lv.4, DP 5000, play cost 5, Champion, Vaccine,
//!   [Wizard]/[Witchelny].
//! Digivolve: Blue Lv.3: Cost 2.
//! [Effect]
//!   ＜Blocker＞ (This Digimon can block in the blocker timing.)
//!   [On Play] If your opponent has no Digimon with digivolution cards, 1 of your Digimon unsuspends.
//!   (Rule) Trait: Has [Ice-Snow] Type.
//! [Inherited]
//!   [When Attacking] [Once Per Turn] Trash the top digivolution card of 1 of your opponent's
//!     Digimon.
//! [Security] (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex7_019::TRASH_TOP_PICK;
use crate::decision::prompt::catalog::ex7_019::UNSUSPEND_PICK;

/// Whether the controller's opponent has ANY field Digimon carrying ≥1 digivolution card.
fn opponent_has_evolved_digimon(ctx: &Ctx) -> bool {
    let opp = 1 - ctx.controller;
    {
        ctx.game.battle(opp).any(|inst| {
            top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| d.is_digimon())
                && digivolution_card_count(ctx.game, inst.iid()) >= 1
        })
    }
}

/// `[On Play]`: if the opponent has no dv-card Digimon, 1 of your Digimon unsuspends.
fn on_play(ctx: &Ctx) -> RunResult {
    if opponent_has_evolved_digimon(ctx) {
        return Ok(Outcome::Nothing);
    }
    let target = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &UNSUSPEND_PICK)?;
    Ok(Outcome::Sequence(
        target
            .into_iter()
            .map(|iid| Op::Unsuspend { iid })
            .collect(),
    ))
}

/// Inherited `[When Attacking][OPT]`: trash the top digivolution card of 1 opponent Digimon
/// (mandatory when a target exists). Any of the opponent's Digimon may be chosen, one without digivolution cards included (Q2007); the trash then simply does nothing.
fn inherited_trash_top(ctx: &Ctx) -> RunResult {
    let cands: Vec<Iid> = ctx
        .all_digimons(Filter::opponent_digimon())
        .into_iter()
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &TRASH_TOP_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::TrashTopDigivolution {
        iid: target,
        count: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX7-019",
    name: "ソーサリモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::WIZARD, crate::TypeTrait::WITCHELNY],
    rule_traits: &["氷雪型"],
    properties: &[Property::Blocker],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] Trash the top digivolution card of 1 of your opponent's Digimon.",
                "【アタック時】[ターンに1回]相手のデジモン1体の進化元を上から1枚破棄する。",
                "【攻擊時】［每回合1次］從最上面廢除對方1隻數碼寶貝的進化元卡1張。",
                "【攻击时】[每回合1次]丢弃对方1只数码宝贝最上方的1张进化源。",
            ),
        },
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
                "[On Play] If your opponent has no Digimon with digivolution cards, 1 of your Digimon unsuspends.",
                "【登場時】進化元を持つ相手のデジモンがいないなら、自分のデジモン1体をアクティブにする。",
                "【登場時】若場上不存在對方持有進化元的數碼寶貝，將我方1隻數碼寶貝置為活動狀態。",
                "【登场时】若对方场上不存在持有进化源的数码宝贝，则将我方的1只数码宝贝转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_trash_top(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MINE: CardDef = CardDef {
        number: "T-MINE",
        name: "Minemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OEGG: CardDef = CardDef {
        number: "T-OEGG",
        name: "Oeggmon",
        card_type: CardType::DigiEgg,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 40;
        g
    }

    // [On Play]: the opponent has only a bare Digimon → unsuspend a chosen suspended Digimon.
    #[test]
    fn unsuspends_when_opponent_has_no_dv_card_digimon() {
        let reg = Registry::new(vec![&CARD, &MINE, &OPP, &OEGG]);
        let mut g = base_game();
        g.memory = 8; // above the play cost 5
        g.players[0].hand = vec!["EX7-019".into()];
        g.players[0].battle.push(inst(2, &["T-MINE"], true)); // my SUSPENDED Digimon
        g.players[1].battle.push(inst(10, &["T-OPP"], false)); // 0 dv cards
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![2])],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 2 && !i.suspended),
            "the chosen Digimon unsuspended"
        );
    }

    // REVERT-PROOF: an opponent Digimon WITH a digivolution card blocks the whole effect — no
    // pause is raised at all, so the suspended ally stays suspended.
    #[test]
    fn no_unsuspend_when_opponent_has_dv_card_digimon() {
        let reg = Registry::new(vec![&CARD, &MINE, &OPP, &OEGG]);
        let mut g = base_game();
        g.memory = 8;
        g.players[0].hand = vec!["EX7-019".into()];
        g.players[0].battle.push(inst(2, &["T-MINE"], true));
        g.players[1]
            .battle
            .push(inst(10, &["T-OEGG", "T-OPP"], false)); // 1 dv card
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.iid == 2 && i.suspended),
            "still suspended"
        );
    }

    // Inherited [When Attacking][Once Per Turn]: trash the top digivolution card of 1 of the
    // opponent's Digimon.
    #[test]
    fn inherited_when_attacking_trashes_top_digivolution_card() {
        let reg = Registry::new(vec![&CARD, &MINE, &OPP, &OEGG]);
        let mut g = base_game();
        // Sorcermon buried under the attacker → only its inherited box is live.
        g.players[0]
            .battle
            .push(inst(1, &["EX7-019", "T-MINE"], false));
        g.players[1]
            .battle
            .push(inst(10, &["T-OEGG", "T-OPP"], true)); // suspended, 1 dv card
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            },
            &[Answer::Iids(vec![10])],
        );
        let c = e.committed();
        assert_eq!(
            c.players[1].trash,
            vec!["T-OEGG".to_string(), "T-OPP".to_string()],
            "the top digivolution card was trashed, then the Digimon lost the battle"
        );
    }

    // No opponent Digimon carries a digivolution card → the inherited box asks nothing.
    #[test]
    fn inherited_when_attacking_silent_without_digivolution_cards() {
        let reg = Registry::new(vec![&CARD, &MINE, &OPP]);
        let mut g = base_game();
        g.players[0]
            .battle
            .push(inst(1, &["EX7-019", "T-MINE"], false));
        g.players[1].battle.push(inst(10, &["T-OPP"], true)); // bare
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            },
            &[Answer::Iids(vec![10])], // the bare Digimon is still offered (Q2007)
        );
        assert_eq!(e.committed().players[1].trash, vec!["T-OPP".to_string()]);
    }
}
