//! BT25-054 GreatGrizzlymon（グレートグリズモン） — Digimon / Green·Black / Lv.5 / DP 7000 / play 8 / Ultimate /
//!   Vaccine / [Beastkin]/[Iliad]/[TS].
//! Digivolve: Green/Black Lv.4: Cost 4 (§4-24 two single-colour OR lines).
//!   [Special Digivolution Condition] [Digivolve] Lv.4 w/[TS] trait: Cost 3.
//! [Effect]
//!   ＜Blocker＞
//!   [On Play] [When Digivolving] Give 1 of your opponent's Digimon "[Start of Your Main Phase]
//!     This Digimon attacks." until their turn ends.
//!   [All Turns] When this Digimon wins a battle, it may digivolve into [Callismon] or [Marsmon]
//!     in the hand without paying the cost.
//! [Inherited]
//!   [All Turns] [Once Per Turn] When this Digimon deletes your opponent's Digimon in battle,
//!     trash their top security card.
//! [Security] (none)
//!
//! References: Q5321, Q6331, Q6332-36, Q6333, Q6334, Q6335, Q6336, Q6337, §14-2-3.

use crate::card_query::catalog::bt25_054 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_054::DIGIV_GATE;
use crate::decision::prompt::catalog::bt25_054::DIGIV_PICK;
use crate::decision::prompt::catalog::bt25_054::GRANT_TARGET;

/// `[On Play]`/`[When Digivolving]`: give 1 opponent Digimon the forced-attack body until their
/// turn ends (mandatory pick).
fn grant_forced_attack(ctx: &Ctx) -> RunResult {
    let Some(t) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &GRANT_TARGET)? else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::GrantEffect {
        targets: vec![t],
        source: "BT25-054".to_string(),
        effect_idx: 1, // the granted "This Digimon attacks" body below
        expires: until_their_turn_end(ctx),
    }]))
}

/// GRANTED body (`ActiveAt::Granted`, `When::StartOf(Main)`): the host Digimon attacks at the
/// start of its controller's main phase (the BT23-056 forced-attack idiom).
fn granted_attacks(ctx: &Ctx) -> RunResult {
    match ctx.self_iid.clone() {
        Some(host) => Ok(Outcome::Sequence(vec![Op::ForceAttack {
            attacker: host,
            end_of_turn: false,
            suspend: true,
            digimon_only: false,
        }])),
        None => Ok(Outcome::Nothing),
    }
}

/// `[All Turns]` on a battle win: this Digimon may digivolve into [Callismon] or [Marsmon] in the
/// hand without paying the cost. Q1740: free is not "requirements waived" — the printed line of
/// the chosen card still has to accept this Digimon.
/// The hand slots this Digimon may digivolve into — the engine's own enumeration, restricted to
/// the two names this card prints.
fn eligible_hand_slots(ctx: &Ctx, me: Iid) -> Vec<usize> {
    ctx.effect_digivolve_candidates(
        &me,
        CardZone::Hand,
        &crate::effect_evolution::catalog::bt25_054::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| query::NAME_EXACT_1.matches(&d) || query::NAME_EXACT_2.matches(&d),
    )
}

fn win_battle_digivolve(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let hand: Vec<CardId> = ctx.game.own_hand().to_vec();
    let cands = eligible_hand_slots(ctx, me.clone());
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DIGIV_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().filter_map(|&i| hand.get(i).cloned()).collect();
        let Some(&hand_index) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &DIGIV_PICK)?
            .first()
            .and_then(|&j| cands.get(j))
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: ctx.controller,
            target: me,
            hand_index,
            payment: Payment::WithoutPaying, // "without paying the cost"
            requirements: crate::effect_evolution::catalog::bt25_054::RESPECT.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// Inherited `[All Turns][OPT]`: on a battle win (winner survives, Q6337), trash the opponent's
/// top security card (mandatory).
fn inherited_win_trash_security(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
        player: 1 - ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT25-054",
    name: "グレートグリズモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        // Dual colour = two single-colour OR lines (§4-24).
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[TS] trait: Cost 3.
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["TS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::BEASTKIN,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::TS,
    ],
    properties: &[Property::Blocker],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[4],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターン1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon deletes your opponent's Digimon in battle, trash their top security card.",
                "【お互いのターン】[ターン1回]このデジモンがバトルで相手のデジモンを消滅させたとき、相手のセキュリティを上から1枚破棄する。",
                "【雙方回合】［每回合1次］此數碼寶貝在對戰中消滅對方的數碼寶貝時，從對方安全區最上面廢除1張卡片。",
                "【双方的回合】[每回合1次]当此数码宝贝通过战斗消灭对方的数码宝贝时，丢弃对方安防区最上方的1张卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Give 1 of your opponent's Digimon \"[Start of Your Main Phase] This Digimon attacks.\" until their turn ends.",
                "【登場時】【進化時】相手のターン終了まで、相手のデジモン1体に「【自分のメインフェイズ開始時】このデジモンでアタックする。」の効果を与える。",
                "【登場時】【進化時】在對方回合結束前，造成對方1隻數碼寶貝「【我方主要階段開始時】使用此數碼寶貝進行攻擊。」的效果。",
                "【登场时】【进化时】直到对方的回合结束为止，给与对方的1只数码宝贝“【我方的主要阶段开始时】用此数码宝贝进行攻击”效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When this Digimon wins a battle, it may digivolve into [Callismon] or [Marsmon] in the hand without paying the cost.",
                "【お互いのターン】このデジモンがバトルに勝ったとき、このデジモンを手札の「カリスモン」/「マルスモン」にコストを支払わず進化できる。",
                "【雙方回合】此數碼寶貝在對戰中獲勝時，此數碼寶貝不需耗費消耗值即可進化成手牌中的「卡利斯托獸」/「瑪爾斯獸」。",
                "【双方的回合】当此数码宝贝在战斗中胜利时，可以不支付费用将此数码宝贝进化成手牌中的“卡利斯兽”/“玛尔斯兽”。",
            ),
        },
        EffectText {
            passive: &[],
            id: "granted-1",
            registrations: &[1],
            section: EffectSection::Granted,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] This Digimon attacks.",
                "【自分のメインフェイズ開始時】このデジモンでアタックする。",
                "【我方主要階段開始時】使用此數碼寶貝進行攻擊。",
                "【我方的主要阶段开始时】用此数码宝贝进行攻击",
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
                run: |ctx| grant_forced_attack(ctx),
            },
        ),
        // effect_idx 1 = the GRANTED forced-attack body (ActiveAt::Granted keeps it out of the
        // printed sweeps; fires only once installed onto an opponent Digimon).
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Granted,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| granted_attacks(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| grant_forced_attack(ctx),
            },
        ),
        // D1: the printed box is "wins a battle" = the win-DETERMINATION family — fires on the
        // Q6333 security-battle and Q6336 prevented-deletion wins too. The INHERITED box below
        // is "deletes your opponent's Digimon in battle" = the OLD actual-deletion family and
        // deliberately stays on `WhenWinningBattle`.
        Effect::new(
            When::WhenBattleWinDetermined,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0, // every win — no [Once Per Turn] on the printed box
                condition: None,
                run: |ctx| win_battle_digivolve(ctx),
            },
        ),
        Effect::new(
            When::WhenWinningBattle,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_win_trash_security(ctx),
            },
        ),
    ],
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
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Callismon]-named Lv.6 shaped like BT25-058: its printed green Lv.5 line accepts
    // GreatGrizzlymon.
    static CALLIS: CardDef = CardDef {
        number: "T-CAL",
        name: "カリスモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // The same name on a card whose only line wants a PURPLE Lv.5 — GreatGrizzlymon (green/black)
    // never meets it.
    static CALLIS_OFF: CardDef = CardDef {
        number: "T-CALX",
        name: "カリスモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 40;
        g
    }

    // [On Play]: the picked opponent Digimon receives the granted forced-attack body.
    #[test]
    fn on_play_grants_forced_attack() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = base();
        g.players[0].hand = vec!["BT25-054".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("opp present");
        assert!(
            opp.installed()
                .iter()
                .any(|ins| ins.source == "BT25-054" && ins.effect_idx == 1),
            "the forced-attack box was granted to the opponent Digimon"
        );
    }

    // [All Turns] battle win (as the TOP): may digivolve into the [Callismon] hand card for free.
    #[test]
    fn win_battle_digivolves_into_callismon_free() {
        let reg = Registry::new(vec![&CARD, &OPP, &CALLIS, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-054"], false));
        g.players[0].hand = vec!["T-CAL".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2]; // the §8-1-3 digivolve draw
        g.players[1].battle.push(inst(10, &["T-OPP"], true));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(options, vec!["T-CAL".to_string()]);
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the battle was won"
        );
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("winner");
        assert_eq!(
            me.stack_top().map(String::as_str),
            Some("T-CAL"),
            "digivolved into [Callismon] mid-attack"
        );
        assert_eq!(c.memory, 10, "the effect digivolve was free");
        assert_eq!(
            c.players[0].hand.len(),
            1,
            "T-CAL left the hand; the digivolve drew 1"
        );
    }

    // Q1740: "without paying the cost" waives the payment, not the requirements. With both
    // [Callismon]s in hand only the one whose printed line accepts GreatGrizzlymon is offered.
    #[test]
    fn a_source_the_printed_line_rejects_is_not_offered() {
        let reg = Registry::new(vec![&CARD, &OPP, &CALLIS, &CALLIS_OFF, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-054"], false));
        g.players[0].hand = vec!["T-CALX".into(), "T-CAL".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        g.players[1].battle.push(inst(10, &["T-OPP"], true));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(
                        options,
                        vec!["T-CAL".to_string()],
                        "the purple-line [Callismon] is not a candidate"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("winner");
        assert_eq!(
            me.stack_top().map(String::as_str),
            Some("T-CAL"),
            "the accepted [Callismon] is the one that landed"
        );
        assert!(
            c.players[0].hand.iter().any(|h| h == "T-CALX"),
            "the rejected [Callismon] stayed in hand"
        );
    }

    // No hand card whose printed line accepts this Digimon → the "may digivolve" gate is never
    // offered.
    #[test]
    fn no_accepting_hand_card_asks_nothing() {
        let reg = Registry::new(vec![&CARD, &OPP, &CALLIS_OFF, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-054"], false));
        g.players[0].hand = vec!["T-CALX".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        g.players[1].battle.push(inst(10, &["T-OPP"], true));
        let mut e = Engine::new(g, &reg);
        let mut saw_gate = false;
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            if crate::card_test_choices::has_offered_selection(&e) {
                saw_gate = true;
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    saw_gate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(!saw_gate, "nothing to digivolve into → nothing is asked");
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("winner");
        assert_eq!(me.stack(), ["BT25-054"], "the stack is unchanged");
        assert_eq!(c.players[0].hand, ["T-CALX"], "the card stayed in hand");
        assert_eq!(c.memory, 10, "nothing was spent");
    }

    // Inherited [All Turns][OPT] (as an UNDER-card): winning a battle trashes the opponent's top
    // security card (mandatory, no decision).
    #[test]
    fn inherited_win_trashes_top_security() {
        let reg = Registry::new(vec![&CARD, &OPP, &BIG, &FILL]);
        let mut g = base();
        g.players[0]
            .battle
            .push(inst(1, &["BT25-054", "T-BIG"], false)); // buried carrier
        g.players[1].battle.push(inst(10, &["T-OPP"], true));
        g.players[1].security = vec!["T-FILL".into(), "T-OPP".into()]; // top = tail = T-OPP
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the battle was won"
        );
        assert_eq!(
            c.players[1].security,
            vec!["T-FILL".to_string()],
            "top security trashed"
        );
        assert!(c.players[1].trash.iter().any(|x| x == "T-OPP"));
    }

    // [When Digivolving] (effect index 2): digivolving into GreatGrizzlymon also grants the
    // forced-attack body.
    #[test]
    fn when_digivolving_grants_forced_attack() {
        static SRC4: CardDef = CardDef {
            number: "T-SRC4",
            name: "Src4mon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC4, &OPP]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-SRC4"], false));
        g.players[0].hand = vec!["BT25-054".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Iids(vec![10])],
        );
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("opp present");
        assert!(
            opp.installed()
                .iter()
                .any(|ins| ins.source == "BT25-054" && ins.effect_idx == 1),
            "the forced-attack box was granted to the opponent Digimon"
        );
    }

    // effect_idx 1 (the GRANTED `[Start of Your Main Phase]` body): once installed on an
    // opponent's Digimon, it forces that Digimon to attack when its controller reaches Main.
    #[test]
    fn granted_body_forces_attack_at_start_of_main() {
        let reg = Registry::new(vec![&CARD, &OPP, &FILL]);
        let mut g = base();
        g.turn = 1; // the GRANT RECIPIENT's turn is about to reach Main
        g.memory = -5; // keep memory on p1's (the turn player's) side, or the turn would already end
        g.phase = Phase::Breeding;
        let mut recipient = inst(10, &["T-OPP"], false);
        recipient.installed_mut().push(Installed {
            display_origin: None,
            id: 0,
            source: "BT25-054".to_string(),
            effect_idx: 1,
            expires: crate::DurationData::UntilNextTurn,
            granter: Some(0),
            granted_source: None,
        });
        g.players[1].battle.push(recipient);
        g.players[0].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::AdvancePhase, &[]);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended),
            "the granted body forced the Digimon to attack (and suspend)"
        );
        assert!(
            c.players[0].security.is_empty(),
            "the forced attack ran a security check against p0"
        );
    }
}
