//! BT19-078 ADR-01 Jeri（ADR-01=ジュリ）: reduce one opponent by 1000 per selected Mother's source.
//! Main places this card under Mother. Q3137 permits declining the inherited attack redirect.

use crate::card_query::catalog::bt19_078 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_078::DEBUFF_PICK;
use crate::decision::prompt::catalog::bt19_078::MOTHER_PICK;
use crate::decision::prompt::catalog::bt19_078::PLACE_PICK;
use crate::decision::prompt::catalog::bt19_078::PLAY_GATE;
use crate::decision::prompt::catalog::bt19_078::PLAY_PICK;
use crate::decision::prompt::catalog::bt19_078::REDIRECT_GATE;

/// A card named [Mother D-Reaper] (bare-bracket = exact name, §2-3-1-2).
fn is_mother(d: &impl CardFacts) -> bool {
    d.matches_name(&query::PRINTED_1)
}

/// `[On Play]`: pick 1 of your [Mother D-Reaper]s, then −1000 DP to one opponent Digimon per its
/// digivolution card.
fn on_play(ctx: &Ctx) -> RunResult {
    let mothers: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| is_mother(&d)))
        .collect();
    if mothers.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(mother) = ctx
        .pick_from_iids_prompt(mothers, 1, 1, &MOTHER_PICK)?
        .into_iter()
        .next()
    else {
        return Ok(Outcome::Nothing);
    };
    let n = digivolution_card_count(ctx.game, mother);
    if n == 0 {
        return Ok(Outcome::Nothing);
    }
    let Some(iid) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid,
        delta: -1000i32.saturating_mul(i32::try_from(n).unwrap_or(i32::MAX)),
        duration: Duration::ThisTurn,
    }]))
}

/// `[Main]`: place THIS Digimon as the bottom digivolution card of a chosen [Mother D-Reaper] you
/// control that has no [ADR-01 Jeri] among its digivolution cards.
fn main_place_under_mother(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let hosts: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon().exclude(Some(me.clone())))
        .into_iter()
        .filter(|iid| top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| is_mother(&d)))
        .filter(|iid| {
            // "without [ADR-01 Jeri] in their digivolution cards" — scan the host's under-cards.
            ctx.game.instance(iid).is_none_or(|inst| {
                !inst
                    .under_cards(ctx.registry)
                    .any(|(_, d)| query::PRINTED_2.matches(&d))
            })
        })
        .collect();
    if hosts.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(host) = ctx
        .pick_from_iids_prompt(hosts, 1, 1, &PLACE_PICK)?
        .into_iter()
        .next()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::PlaceUnderAsDigivolution {
        source: me,
        host,
    }]))
}

/// Inherited `[Opponent's Turn]`: when an opponent's Digimon attacks, you may play 1 [ADR-01 Jeri]
/// from the carrier's digivolution cards free, then optionally (Q3137) redirect the attack to it.
fn inherited_when_opponent_attacks(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() == ctx.controller {
        return Ok(Outcome::Nothing); // [Opponent's Turn]
    }
    let Event::Attacking { .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(carrier) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // A [ADR-01 Jeri] card among the carrier's digivolution cards (strictly below the active top).
    let Some(inst) = ctx.game.instance(&carrier) else {
        return Ok(Outcome::Nothing);
    };
    let mut cands: Vec<(usize, CardId)> = Vec::new();
    for (idx, source_id, d) in inst.under_cards_with_ids(ctx.registry) {
        if query::PRINTED_2.matches(&d) {
            cands.push((idx, source_id.to_string()));
        }
    }
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let locations: Vec<_> = cands
            .iter()
            .map(|(position, _)| (carrier.clone(), *position))
            .collect();
        let Some(selected) = ctx
            .for_play(
                ctx.controller,
                CardZone::Under,
                ctx.choose_under_locations_prompt(&locations, (1, 1), &PLAY_PICK),
            )?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };

        // The redirect target is the instance the play reported; a play the §15-1-3 / DP-threshold
        // lock barred reports none, and there is no "Digimon this effect played" to redirect to.
        Ok(Outcome::then_sequence(
            vec![Op::PlayUnderCardAsDigimon {
                card: selected,
                payment: Payment::WithoutPaying,
                trigger_on_play: true,
                then_grant: None,
            }],
            |ctx, applied| {
                // "If you did, ..." — a play that reported no instance was blocked, so the redirect
                // is not offered at all.
                let Some(played_iid) = applied.played().first().cloned() else {
                    return Ok(Outcome::Nothing);
                };
                // "you may change the attack target to the Digimon this effect played." (Q3137 — optional.)
                if !ctx.pick_yesno_prompt(&REDIRECT_GATE)? {
                    return Ok(Outcome::Nothing);
                }
                Ok(Outcome::Sequence(vec![Op::SwitchAttackTarget {
                    target: AttackTarget::Digimon(played_iid),
                }]))
            },
        ))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT19-078",
    name: "ADR-01=ジュリ",
    card_type: CardType::Digimon,
    colors: &[Color::White],
    form: Form::DReaper,
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(5),
    traits: &[crate::TypeTrait::ESPIONAGE_AGENT],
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
                "[On Play] For each digivolution card of 1 of your [Mother D-Reaper]s, 1 of your opponent's Digimon gets -1000 DP for the turn.",
                "【登場時】ターン終了まで、相手のデジモン1体を自分の「マザー デ・リーパー」1体の進化元1枚ごとに、DP-1000。",
                "【登場時】在回合結束前，我方1隻「母型數碼死神」每有1張進化元卡，對方1隻數碼寶貝的DP值-1000。",
                "【登场时】直到回合结束为止，我方的1只“母型数码死神”每持有1张进化源，对方1只数码宝贝的DP-1000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Place this Digimon as the bottom digivolution card of any of your [Mother D-Reaper]s without [ADR-01 Jeri] in their digivolution cards.",
                "【メイン】このデジモンを進化元に「ADR-01=ジュリ」がない自分の「マザー デ・リーパー」の進化元の下に置く。",
                "【主要】將此數碼寶貝放置在我方進化元沒有「ADR-01=樹莉型」的「母型數碼死神」的進化元下面。",
                "【主要】将此数码宝贝置于我方进化源中没有“ADR-01=树莉”的“母型数码死神”的进化源最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Opponent's Turn]",
                "【相手のターン】",
                "【對方回合】",
                "【对方的回合】",
            )),
            text: PromptText::new(
                "[Opponent's Turn] When one of your opponent's Digimon attacks, you may play 1 [ADR-01 Jeri] from this Digimon's digivolution cards without paying the cost. If you did, you may change the attack target to the Digimon this effect played.",
                "【相手のターン】相手のデジモンがアタックしたとき、このデジモンの進化元から、「ADR-01=ジュリ」1枚をコストを支払わずに登場できる。そうしたなら、アタックの対象をこの効果で登場したデジモンに変更できる。",
                "【對方回合】對方的數碼寶貝攻擊時，從此數碼寶貝的進化元中，1張「ADR-01=樹莉型」不需耗費消耗值即可登場。若有進行此動作，可將攻擊對象變更為以此效果登場的數碼寶貝。",
                "【对方的回合】当对方的数码宝贝进行攻击时，可从此数码宝贝的进化源中，不支付费用登场1张“ADR-01=树莉”。若那样做的话，则可以将攻击对象变更为通过此效果登场的数码宝贝。",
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
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_place_under_mother(ctx),
            },
        ),
        Effect::new(
            When::WhenOpponentAttacks,
            EffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_when_opponent_attacks(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A stand-in [Mother D-Reaper] (out-of-set) — a host/carrier for the [On Play] / [Main] / inherited.
    static MOTHER: CardDef = CardDef {
        number: "T-MOTHER",
        name: "マザー デ・リーパー",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(20),
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-UND",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A small attacker (DP 1000 < Jeri's 2000) — so a redirected Jeri wins the battle.
    static SMALL_ATK: CardDef = CardDef {
        number: "T-SATK",
        name: "Smallatk",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn no_level_and_dreaper_form() {
        assert!(!(CARD.level).exists());
        assert_eq!(CARD.form.as_trait(), ["デ・リーパー"]);
        assert!(CARD.digivolve.is_empty(), "no digivolve requirements");
    }

    // Two Mother sources reduce one chosen opponent by 2000 DP.
    #[test]
    fn on_play_minus1000_per_mother_digivolution_card() {
        let reg = Registry::new(vec![&CARD, &MOTHER, &UNDER, &OPP, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 50;
        // A Mother with 2 under-cards (digivolution-card count = 2).
        g.players[0]
            .battle
            .push(inst(1, &["T-UND", "T-UND", "T-MOTHER"]));
        g.players[0].hand = vec!["BT19-078".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        g.players[1].battle.push(inst(11, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        let mut debuffs = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    // the Mother pick (forced)
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChooseDigimon { .. } => {
                    debuffs += 1;
                    assert_eq!(
                        debuffs, 1,
                        "choose only one opponent for the whole reduction"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(debuffs, 1);
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            4000,
            "one target receives both reductions"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 11),
            6000,
            "the other opponent is untouched"
        );
    }

    // [Main]: place ADR-01 Jeri as the bottom digivolution card of a [Mother D-Reaper] without a Jeri.
    #[test]
    fn main_places_self_under_mother() {
        let reg = Registry::new(vec![&CARD, &MOTHER, &UNDER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT19-078"])); // Jeri (self)
        g.players[0].battle.push(inst(2, &["T-UND", "T-MOTHER"])); // a Mother (no Jeri under it yet)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Jeri left its own slot (placed under)"
        );
        let mother = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("mother");
        assert_eq!(
            mother.stack_bottom().map(String::as_str),
            Some("BT19-078"),
            "Jeri is the BOTTOM digivolution card"
        );
        assert_eq!(
            mother.stack_top().map(String::as_str),
            Some("T-MOTHER"),
            "the Mother is still the active top"
        );
    }

    // [Main] no-op when the only Mother already has a Jeri under it.
    #[test]
    fn main_skips_mother_already_holding_a_jeri() {
        let reg = Registry::new(vec![&CARD, &MOTHER, &UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT19-078"]));
        g.players[0].battle.push(inst(2, &["BT19-078", "T-MOTHER"])); // a Mother that ALREADY holds a Jeri
        let mut e = Engine::new(g, &reg);
        let _ = e.act(Action::ActivateMain { iid: 1 });
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "Jeri stayed (no eligible Mother)"
        );
    }

    // Inherited [Opponent's Turn]: when an opponent attacks, play a [ADR-01 Jeri] from under the Mother
    // for free and redirect the attack to it (Q3137); the small attacker loses the battle to Jeri (2000).
    #[test]
    fn inherited_plays_jeri_and_redirects_attack() {
        let reg = Registry::new(vec![&CARD, &MOTHER, &SMALL_ATK, &FILLER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = -3;
        g.next_iid = 50;
        // p0 Mother with a [ADR-01 Jeri] as its bottom digivolution card.
        g.players[0].battle.push(inst(1, &["BT19-078", "T-MOTHER"]));
        g.players[0].security = vec![SecCard::down("T-FILL".into())];
        // p1 attacks the player (the inherited reactor redirects to the freshly-played Jeri).
        g.players[1].battle.push(inst(10, &["T-SATK"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // play Jeri, then redirect
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the under-Jeri pick
                // The freshly-played Jeri's own [On Play] forces a [Mother D-Reaper] pick (1 option).
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // The Jeri was played from under the Mother (a new field instance), and the redirected small
        // attacker (1000 DP) lost to it (2000 DP) → the attacker was deleted.
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid != 1 && i.stack_top().map(String::as_str) == Some("BT19-078")),
            "a new ADR-01 Jeri was played to the battle area"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the redirected attacker lost to Jeri (2000 > 1000)"
        );
        assert_eq!(
            c.players[0].security.len(),
            1,
            "the player took no security damage (attack redirected to Jeri)"
        );
    }

    // The play-from-under is BLOCKED (§15-1-3 effect-play lock), so no Jeri enters. The
    // redirect must not be offered at all — the forecast it replaces named a number nobody held, and
    // `Op::SwitchAttackTarget` would have aimed the attack at a phantom.
    #[test]
    fn a_blocked_play_redirects_nothing() {
        let reg = Registry::new(vec![&CARD, &MOTHER, &SMALL_ATK, &FILLER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = -3;
        g.next_iid = 50;
        g.cant_play_digimon_by_effect = Some(0);
        g.players[0].battle.push(inst(1, &["BT19-078", "T-MOTHER"]));
        g.players[0].security = vec![SecCard::down("T-FILL".into())];
        g.players[1].battle.push(inst(10, &["T-SATK"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.iid != 1 && i.stack_top().map(String::as_str) == Some("BT19-078")),
            "the lock blocked the play — no new Jeri entered"
        );
        // The decisive fact: the attack was NOT re-aimed at a Digimon, so it went through to the
        // player and checked security as normal. (What happens in that security battle is the
        // security card's business, not this effect's.)
        assert!(
            c.players[0].security.is_empty(),
            "with no redirect the attack hit the player's security as normal"
        );
    }
}
