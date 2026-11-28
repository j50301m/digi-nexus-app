//! BT12-017 EmperorGreymon（カイゼルグレイモン） — digimon / red / Lv.6 / DP 11000 / play 11 / Hybrid / Variable / [Dragon Warrior].
//! Digivolve: colors red; cost 3; level 5.
//! Effect: ≪セキュリティアタック+1≫（このデジモンのチェックする枚数+1）【進化時】DP6000以下の相手のデジモン1体を消滅させる。このデジモンの進化元に赤のテイマーカードがあるとき、代わりにこのデジモンのDP以下の相手のデジモン1体を消滅させる。【消滅時】自分の手札かトラッシュから、「神原拓也」1枚をコストを支払わずに登場できる。
//! Inherited: (none)
//! Security: (none)

use crate::card_query::catalog::bt12_017 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt12_017::DELETE_PICK;
use crate::decision::prompt::catalog::bt12_017::PLAY_TAKUYA_GATE;

/// Whether SELF has a RED Tamer card among its digivolution cards (under-cards, strictly below top).
fn has_red_tamer_dv_card(ctx: &Ctx, iid: Iid) -> bool {
    ctx.game.instance(&iid).is_some_and(|inst| {
        inst.under_cards(ctx.registry).any(|(_, d)| {
            d.printed_card_type() == CardType::Tamer && d.printed_colors().contains(&Color::Red)
        })
    })
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // The DP cap: this Digimon's effective DP if a red Tamer dv-card is present, else 6000.
    let cap = if has_red_tamer_dv_card(ctx, me.clone()) {
        ctx.dp(&me)
    } else {
        CardNumber::new(6000_i32).plus(ctx.dp_deletion_cap_bonus())
    };
    let cands: Vec<Iid> = ctx
        .all_digimons(Filter::opponent_digimon())
        .into_iter()
        .filter(|iid| ctx.dp(iid) <= cap)
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    match ctx
        .pick_from_iids_prompt(cands, 1, 1, &DELETE_PICK)?
        .first()
    {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::Delete { iid: iid.clone() }])),
        None => Ok(Outcome::Nothing),
    }
}

fn on_deletion_play_takuya(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(
        ctx,
        &[Zone::Hand, Zone::Trash],
        |d| query::NAME_EXACT_TAKUYA_KANBARA.matches(&d),
        &PLAY_TAKUYA_GATE,
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT12-017",
    name: "カイゼルグレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    form: Form::Hybrid,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::DRAGON_WARRIOR],
    attribute: Attribute::Variable,
    properties: &[Property::SecurityAttack(1)],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 [Takuya Kanbara] from your hand or trash without paying the cost.",
                "【消滅時】自分の手札かトラッシュから、「神原拓也」1枚をコストを支払わずに登場できる。",
                "【消滅時】從我方的手牌或廢卡區中，1張「神原拓也」不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的手牌或废弃区中，不支付费用登场1张“神原拓也”。",
            ),
        },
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
                "[When Digivolving] Delete 1 of your opponent's Digimon with 6000 DP or less. If this Digimon has a red Tamer card in its digivolution cards, delete 1 of your opponent’s Digimon with DP less than or equal to this Digimon’s DP instead.",
                "【進化時】DP6000以下の相手のデジモン1体を消滅させる。このデジモンの進化元に赤のテイマーカードがあるとき、代わりにこのデジモンのDP以下の相手のデジモン1体を消滅させる。",
                "【進化時】消滅對方1隻DP值6000以下的數碼寶貝。此數碼寶貝的進化元中有紅色馴獸師卡時，則可消滅對方1隻DP值低於此數碼寶貝的數碼寶貝。",
                "【进化时】消灭对方1只DP不高于6000的数码宝贝。当此数码宝贝的进化源中存在红色驯兽师卡牌时，则效果改为消灭对方1只DP不高于此数码宝贝DP的数码宝贝。",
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
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_play_takuya(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static RED5: CardDef = CardDef {
        number: "T-R5",
        name: "Red5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static RED_TAMER: CardDef = CardDef {
        number: "T-RT",
        name: "RedTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static FOE6K: CardDef = CardDef {
        number: "T-F6K",
        name: "Foe6kmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FOE10K: CardDef = CardDef {
        number: "T-F10K",
        name: "Foe10kmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(10000),
        play_cost: CardNumber::new(10),
        ..CardDef::EMPTY
    };
    static TAKUYA: CardDef = CardDef {
        number: "T-TAK",
        name: "神原拓也",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving] WITHOUT a red Tamer dv-card: cap = 6000, so only the 6000 foe is a target.
    #[test]
    fn digivolving_deletes_within_6000_cap() {
        let reg = Registry::new(vec![&CARD, &RED5, &FOE6K, &FOE10K]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-R5"]));
        g.players[0].hand = vec!["BT12-017".into()];
        g.players[0].deck = vec!["T-R5".into()];
        g.players[1].battle.push(inst(10, &["T-F6K"])); // 6000 ≤ 6000 → targetable
        g.players[1].battle.push(inst(11, &["T-F10K"])); // 10000 > 6000 → NOT targetable
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        match e.decision().map(|d| &d.kind) {
            Some(DecisionKind::ChooseDigimon { options, .. }) => {
                assert!(
                    options.contains(&10) && !options.contains(&11),
                    "only the 6000 foe under cap"
                );
            }
            other => panic!("expected ChooseDigimon, got {other:?}"),
        }
        r = e.answer_choice(Answer::Iids(vec![10]));
        assert_eq!(r, StepResult::Idle);
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "6000 foe deleted"
        );
    }

    // [When Digivolving] WITH a red Tamer dv-card: cap = this Digimon's DP (11000), so the 10000 foe
    // becomes a legal target.
    #[test]
    fn red_tamer_dv_card_raises_cap_to_own_dp() {
        let reg = Registry::new(vec![&CARD, &RED5, &RED_TAMER, &FOE10K]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        // Source already has a red Tamer under it → after digivolve, EmperorGreymon's stack has it.
        g.players[0].battle.push(inst(1, &["T-RT", "T-R5"]));
        g.players[0].hand = vec!["BT12-017".into()];
        g.players[0].deck = vec!["T-R5".into()];
        g.players[1].battle.push(inst(11, &["T-F10K"])); // 10000 ≤ 11000 (own DP) → targetable
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        match e.decision().map(|d| &d.kind) {
            Some(DecisionKind::ChooseDigimon { options, .. }) => {
                assert!(
                    options.contains(&11),
                    "10000 ≤ own DP (11000) under raised cap"
                );
            }
            other => panic!("expected ChooseDigimon, got {other:?}"),
        }
        r = e.answer_choice(Answer::Iids(vec![11]));
        assert_eq!(r, StepResult::Idle);
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 11),
            "10000 foe deleted"
        );
    }

    // [On Deletion]: lose a battle, then play a [Takuya Kanbara] from hand for free.
    #[test]
    fn on_deletion_plays_takuya() {
        static BIG: CardDef = CardDef {
            number: "T-BIG",
            name: "Bigmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(7),
            dp: CardNumber::new(15000),
            play_cost: CardNumber::new(15),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &TAKUYA, &BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT12-017"]));
        g.players[0].hand = vec!["T-TAK".into()];
        g.players[1].battle.push({
            let mut b = inst(20, &["T-BIG"]);
            b.suspended = true; // a legal attack target
            b
        });
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(20),
        });
        let mut opted = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            if crate::card_test_choices::has_offered_selection(&e) && (!opted) {
                opted = true;
            }
            r = match kind {
                DecisionKind::YesNo if !opted => {
                    opted = true;
                    e.answer_choice(Answer::Bool(true)) // opt to play Takuya on deletion
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "EmperorGreymon lost the battle"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-TAK")),
            "Takuya Kanbara was played from hand for free on deletion"
        );
    }
}
