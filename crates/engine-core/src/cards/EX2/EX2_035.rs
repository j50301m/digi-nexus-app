//! EX2-035 Cyberdramon（サイバードラモン） — Digimon / Black / Lv.5 / DP 10000 / play 8 / Ultimate / Vaccine / [Cyborg].
//! Digivolve: Black Lv.4: Cost 3.
//! [Effect] [When Digivolving] You may play 1 [Ryo Akiyama] from your hand without paying its memory
//!            cost.
//!          [Your Turn] While you have no Tamers in play, this Digimon can't attack players.
//! [Inherited] [When Attacking][Once Per Turn] If you have 2 or more black Tamers in play,
//!            ＜De-Digivolve 1＞ 1 of your opponent's Digimon. (Trash 1 card from the top of one of
//!            your opponent's Digimon. If it has no digivolution cards, or becomes a level 3 Digimon,
//!            you can't trash any more cards.)
//! [Security] (none)
//! Q&A: Q3325 — the inherited effect activates as normal (a gained keyword still fires with no
//!   Tamers in play; the memory-of-play restriction is separate from the inherited box).

use crate::card_query::catalog::ex2_035 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex2_035::DEDIGIVOLVE_PICK;
use crate::decision::prompt::catalog::ex2_035::PLAY_RYO_GATE;

/// [Ryo Akiyama] — a Tamer card with that exact name.
fn is_ryo_akiyama(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Tamer && query::NAME_EXACT_1.matches(&d)
}

/// The number of the controller's battle-area black Tamers (top = a black Tamer).
fn black_tamers_in_play<'registry>(
    game: Board<'_>,
    registry: impl RegistryRead<'registry>,
    player: Pid,
) -> usize {
    let registry = registry.read_registry();

    game.battle(player)
        .filter(|i| {
            top_card_def(game, registry, i.iid())
                .is_some_and(|d| d.is_tamer() && d.has_color(Color::Black))
        })
        .count()
}

fn when_digivolving_play_ryo(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], is_ryo_akiyama, &PLAY_RYO_GATE)
}

/// `[Your Turn]` while you have NO Tamer in play → can't attack players.
fn cant_attack_players_while_no_tamers_condition(pctx: &PersistentCtx) -> bool {
    let has_tamer = pctx
        .game
        .battle(pctx.controller)
        .any(|i| top_card_def(pctx.game, pctx.registry, i.iid()).is_some_and(|d| d.is_tamer()));
    !has_tamer
}

fn inherited_attack_dedigivolve(ctx: &Ctx) -> RunResult {
    if black_tamers_in_play(ctx.game, ctx.registry, ctx.controller) < 2 {
        return Ok(Outcome::Nothing);
    }
    let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGIVOLVE_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::DeDigivolve {
        iid: target,
        max: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX2-035",
    name: "サイバードラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(10000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::CYBORG],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: cant_attack_players_while_no_tamers_condition,
            grants: &[Modifier::Restrict(Restriction::AttackPlayers)],
        },
    }],
    effect_texts: &[
        EffectText {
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
                "[When Digivolving] You may play 1 [Ryo Akiyama] from your hand without paying its memory cost.",
                "【進化時】自分の手札から、「秋山遼」1枚をコストを支払わずに登場できる。",
                "【進化時】從我方手牌中，1張「秋山遼」不需耗費消耗值即可登場。",
                "【进化时】可以从我方的手牌中，不支付费用登场1张“秋山辽”。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking][Once Per Turn]",
                "【アタック時】［ターンに1回］",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking][Once Per Turn] If you have 2 or more black Tamers in play, ＜De-Digivolve 1＞ 1 of your opponent's Digimon. (Trash 1 card from the top of one of your opponent's Digimon. If it has no digivolution cards, or becomes a level 3 Digimon, you can't trash any more cards.)",
                "【アタック時】［ターンに1回］黒の自分のテイマーが2体以上いるとき、相手のデジモン1体を≪退化1≫（相手のデジモンに重ねられたカードを、上から1枚破棄する。進化元がなくなるか、Lv.3のデジモンになったらそれ以上破棄できない）する。",
                "【攻擊時】［每回合1次］場上存在我方黑色馴獸師2隻以上時，將對方1隻數碼寶貝《退化1》（從最上面開始廢除1張對方疊在數碼寶貝上的卡片。若進化元消失，或成為Lv.3的數碼寶貝就無法再廢除）。",
                "【攻击时】[每回合1次]当我方的场上存在2张或更多黑色驯兽师时，将对方的1只数码宝贝《退化1》（丢弃重叠在对方数码宝贝最上方的1张卡牌。若已无任何进化源，或数码宝贝达到Lv.3则不再丢弃）。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving_play_ryo(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_attack_dedigivolve(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static RYO: CardDef = CardDef {
        number: "T-RYO",
        name: "秋山遼",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: opting in plays [Ryo Akiyama] from hand for free.
    #[test]
    fn when_digivolving_plays_ryo() {
        let reg = Registry::new(vec![&CARD, &RYO, &SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-SRC"]));
        g.players[0].hand = vec!["EX2-035".into(), "T-RYO".into()];
        g.players[0].deck = vec!["T-SRC".into()]; // §8-1-3 draw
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // play Ryo
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-RYO")),
            "Ryo Akiyama played from hand for free"
        );
    }

    // A second black Tamer, so the inherited box's ≥2 gate can open.
    static TAMER2: CardDef = CardDef {
        number: "T-BTAM2",
        name: "Blacktamer",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // Inherited box (effect index 1) end-to-end: buried under a carrier, attacking with 2 black
    // Tamers in play ＜De-Digivolve 1＞s an opponent Digimon (its top card is trashed).
    #[test]
    fn inherited_attack_dedigivolves_with_two_black_tamers() {
        let reg = Registry::new(vec![&CARD, &RYO, &SRC, &TAMER2]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["EX2-035", "T-SRC"])); // EX2-035 = digivolution card
        g.players[0].battle.push(inst(2, &["T-RYO"]));
        g.players[0].battle.push(inst(3, &["T-BTAM2"]));
        g.players[1].battle.push(inst(10, &["T-SRC", "T-SRC"])); // 1 digivolution card ⇒ eligible
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player, // no security ⇒ no battle to unwind the assertion
            },
            &[Answer::Iids(vec![10])],
        );
        let c = e.committed();
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .map(|i| i.stack().len()),
            Some(1),
            "＜De-Digivolve 1＞ trashed the top card of the opponent's stack"
        );
        assert_eq!(c.players[1].trash, vec!["T-SRC".to_string()]);
    }

    // One black Tamer: the same attack leaves the opponent's stack alone.
    #[test]
    fn inherited_attack_below_two_black_tamers_does_nothing() {
        let reg = Registry::new(vec![&CARD, &RYO, &SRC, &TAMER2]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["EX2-035", "T-SRC"]));
        g.players[0].battle.push(inst(2, &["T-RYO"]));
        g.players[1].battle.push(inst(10, &["T-SRC", "T-SRC"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        assert_eq!(
            e.committed().players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .map(|i| i.stack().len()),
            Some(2),
            "below 2 black Tamers ⇒ no ＜De-Digivolve＞"
        );
    }

    // Regression: "2 or more black Tamers" counts CURRENT colour — a printed-blue Tamer
    // an effect made black (§2-2 gained colour, Q1728) is the second black Tamer, so the
    // ＜De-Digivolve 1＞ fires. (The printed read counted 1 and did nothing.)
    #[test]
    fn inherited_counts_a_tamer_that_is_black_only_by_effect() {
        static BLUE_TAMER: CardDef = CardDef {
            number: "T-BLT",
            name: "Bluetamer",
            card_type: CardType::Tamer,
            colors: &[Color::Blue],
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &RYO, &SRC, &BLUE_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["EX2-035", "T-SRC"]));
        g.players[0].battle.push(inst(2, &["T-RYO"]));
        let mut tamer = inst(3, &["T-BLT"]); // printed BLUE
        tamer.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Black),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(tamer);
        g.players[1].battle.push(inst(10, &["T-SRC", "T-SRC"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Iids(vec![10])],
        );
        assert_eq!(
            e.committed().players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .map(|i| i.stack().len()),
            Some(1),
            "the blue-printed Tamer is black NOW ⇒ 2 black Tamers ⇒ ＜De-Digivolve 1＞ fired"
        );
    }

    // [Your Turn] restriction toggles with Tamer presence.
    #[test]
    fn cant_attack_players_only_when_no_tamers() {
        let reg = Registry::new(vec![&CARD, &RYO]);
        let mut g = Game::new();
        g.turn = 0; // your turn
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["EX2-035"]));
        let restrict = Modifier::Restrict(Restriction::AttackPlayers);
        assert!(
            crate::collect_modifiers(&g, &reg, 1).contains(&restrict),
            "no Tamers → can't attack players"
        );
        g.players[0].battle.push(inst(2, &["T-RYO"])); // a Tamer in play
        assert!(
            !crate::collect_modifiers(&g, &reg, 1).contains(&restrict),
            "a Tamer in play → restriction lifted"
        );
    }
}
