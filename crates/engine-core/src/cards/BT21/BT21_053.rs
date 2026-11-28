//! BT21-053 Watchmon（ウォッチモン） — Digimon / Black / Lv.3 / DP 1000 / play 3 / Stnd./Appmon / Tool / [Clock].
//! Digivolve: Black Lv.2: Cost 0. PLUS [Special Digivolution Condition] [Digivolve] Lv.2 w/[Appmon]
//!   trait: Cost 0.
//! [Effect]
//!   [On Play] Until your opponent's turn ends, 1 of their Digimon can't attack players.
//!   [Link DP] +2000 DP
//! [Link Effect]
//!   ＜Link＞ [Appmon] trait: Cost 1
//!   [When Linking] Until your opponent's turn ends, 1 of their Digimon can't attack players.
//! [Security] (none)
//! (no official Q&A)
//!
//! References: §11-2-7, §2-6.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_053::CANT_ATTACK_PICK;

/// Shared `[On Play]` / `[When Linking]` body: 1 opponent Digimon can't attack players until their
/// turn ends (mandatory — forced pick when one exists).
fn cant_attack_players(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx
        .pick_from_iids_prompt(
            ctx.all_digimons(Filter::opponent_digimon()),
            1,
            1,
            &CANT_ATTACK_PICK,
        )?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Restrict {
        iid: target,
        restriction: Restriction::AttackPlayers,
        duration: until_their_turn_end(ctx),
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT21-053",
    name: "ウォッチモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.2 w/[Appmon] trait: Cost 0.
        DigivolveReq {
            level: Some(2),
            traits: &["アプモン"],
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CLOCK],
    attribute: Attribute::Tool,
    form: Form::AppStandard,
    link_dp: 2000,
    link: Some(LinkReq {
        min_level: None,
        traits: &["アプモン"],
        name: None,
        cost: 1,
        name_exact: None,
        in_text: None,
    }),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Until your opponent's turn ends, 1 of their Digimon can't attack players.",
                "【登場時】相手のターン終了まで、相手のデジモン1体はプレイヤーにアタックできない。",
                "【登場時】在對方回合結束前，對方1隻數碼寶貝無法攻擊玩家。",
                "【登场时】直到对方的回合结束为止，对方的1只数码宝贝无法攻击玩家。",
            ),
        },
        EffectText {
            passive: &[],
            id: "link-1",
            registrations: &[1],
            section: EffectSection::Link,
            heading: Some(PromptText::new(
                "[When Linking]",
                "【リンク時】",
                "【連線時】",
                "【链接时】",
            )),
            text: PromptText::new(
                "[When Linking] Until your opponent's turn ends, 1 of their Digimon can't attack players.",
                "【リンク時】相手のターン終了まで、相手のデジモン1体はプレイヤーにアタックできない。",
                "【連線時】在對方回合結束前，對方1隻數碼寶貝無法攻擊玩家。",
                "【链接时】直到对方的回合结束为止，对方的1只数码宝贝无法攻击玩家。",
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
                run: |ctx| cant_attack_players(ctx),
            },
        ),
        Effect::new(
            When::WhenLinking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Link,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| cant_attack_players(ctx),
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
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // players until their turn ends (same body as [On Play], separate effect slot).
    #[test]
    fn when_linking_restricts_attack_players() {
        static HOST53: CardDef = CardDef {
            number: "T-H53",
            name: "Host53mon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            traits: &[crate::TypeTrait::APPMON],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST53, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-H53"])); // an [Appmon] host
        g.players[0].hand = vec!["BT21-053".into()]; // Watchmon as a link card
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Link {
            player: 0,
            source: LinkSource::Hand(0),
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            crate::collect_modifiers(c, &reg, 10)
                .contains(&Modifier::Restrict(Restriction::AttackPlayers)),
            "the opponent Digimon can't attack players when Watchmon got linked"
        );
    }

    #[test]
    fn data_lines() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["アプモン"] && r.cost == 0)
        );
        assert_eq!(
            CARD.link.as_ref().map(|l| (l.traits, l.cost)),
            Some((&["アプモン"][..], 1))
        );
        assert!(
            test_base_traits(&CARD).any(|t| t == "ツール"),
            "§2-3-2: [Tool] is the attribute cell, and the attribute cell is a trait"
        );
    }

    // [On Play]: an opponent Digimon gets Restriction::AttackPlayers. +2000 DP on top.
    #[test]
    fn on_play_restricts_attack_players() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT21-053".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            crate::collect_modifiers(c, &reg, 10)
                .contains(&Modifier::Restrict(Restriction::AttackPlayers)),
            "the opponent Digimon can't attack players"
        );
        // +2000 DP on a Watchmon top.
        let watch = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT21-053"))
            .unwrap();
        assert_eq!(
            crate::effective_dp(c, &reg, watch.iid),
            1000,
            "base DP on top"
        );
    }
}
