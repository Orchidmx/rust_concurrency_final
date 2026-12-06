use std::collections::VecDeque;
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;

use crate::client::policy::{Capacity, Policy, WaitingTask};
use crate::client::recording::{Counters, TaskRecord};
use crate::client::workload::{CPU_BUDGET, NUM_WORKERS, Task, TaskKind}; //switch workload
use crate::engine::Pool;

// my job manager!! first come first served, like the line at the store.
// whoever came first goes first and nobody cuts. thats the fairest so its the best

//well in this case i think there needs to be a level of priority to each job some might be more important and need to be in a priority list 
/// How long a job may wait before it gets top priority (anti-starvation). Tune: 100 / 200 / 500 ms.
const STARVE_AFTER: Duration = Duration::from_millis(200);
/// When this many Cpu jobs are waiting, allow 2 Cpu jobs at once instead of 1.
const CPU_BACKLOG: usize = 4;
/// If the starving job doesn't fit, hold everything back until it does (true),
/// or keep dispatching other jobs that fit (false).
const HOLD_FOR_STARVING: bool = true;

/// Keeps waiting jobs in arrival order; picks a job that fits instead of
/// blocking behind the oldest one, while balancing Cpu and Io jobs.
#[derive(Default)]
pub(crate) struct Solution {
    q: VecDeque<WaitingTask>,
}

impl Solution {
    /// Cpu jobs currently holding resources, worked out from `free`:
    /// c + i = used slots and 35c + 10i = used budget, so c = (budget - 10*slots) / 25.
    fn cpu_running(free: Capacity) -> usize {
        let used_slots = NUM_WORKERS.saturating_sub(free.slots) as u32;
        let used_budget = CPU_BUDGET.saturating_sub(free.budget);
        (used_budget.saturating_sub(10 * used_slots) / 25) as usize
    }

    /// Index of the oldest waiting job that fits and matches `want`.
    fn first_fit(&self, free: Capacity, want: impl Fn(&WaitingTask) -> bool) -> Option<usize> {
        self.q.iter().position(|j| free.fits(j) && want(j))
    }
}

impl Policy for Solution {
    fn push(&mut self, job: WaitingTask) {
        // Arrival order is kept, so the front is always the oldest waiting job.
        self.q.push_back(job);
    }

    fn pop(&mut self, free: Capacity, now: Duration) -> Option<WaitingTask> {
        let oldest = self.q.front()?;

        // 1. Starvation check: a job that waited too long goes first.
        if now.saturating_sub(oldest.arrived_at) >= STARVE_AFTER {
            if free.fits(oldest) {
                return self.q.pop_front();
            }
            if HOLD_FOR_STARVING {
                // Something must be running (every job fits an idle system),
                // so a finish will wake the manager and free room for it.
                return None;
            }
        }

        // 2. Cpu/Io balance: how many Cpu jobs may hold resources at once.
        let cpu_waiting = self.q.iter().filter(|j| j.task.kind == TaskKind::Cpu).count();
        let max_cpu = if cpu_waiting >= CPU_BACKLOG { 2 } else { 1 };
        let prefer_cpu = Self::cpu_running(free) < max_cpu;

        // Preferred kind first; otherwise anything that fits rather than idle.
        let index = self
            .first_fit(free, |j| (j.task.kind == TaskKind::Cpu) == prefer_cpu)
            .or_else(|| self.first_fit(free, |_| true))?;

        // 3. Nothing fits -> the `?` above returned None.
        self.q.remove(index)
    }

    fn len(&self) -> usize {
        self.q.len()
    }
}

// the engine was missing some stuff so i put it all here, way easier to find :)
impl Solution {
    // job got sent to a worker so it takes a worker. budget is NOT counted here on purpose!!
    // the job is just sitting in the channel so why would it use budget. see on_start

    //Dispatch will now reserve the slot and the cost as well + the manaeger next fit check already sees jobs waiting
    pub(crate) fn on_dispatch(c: &mut Counters, t: &Task) {
        c.workers_reserved += 1;
        c.dispatched += 1;
        c.cpu_reserved += t.cpu_cost;
        c.peak_workers = c.peak_workers.max(c.workers_reserved);
        c.peak_cpu = c.peak_cpu.max(c.cpu_reserved);
    }

    // ok NOW the job is actually running so NOW it uses budget. zero wasted budget
    pub(crate) fn on_start(c: &mut Counters, _t: &Task) {
        c.started += 1;
    }

    // how many workers and how much budget are free. the min(100) is just so it cant
    // go negative, it never goes over 100 anyway bc the manager checks first lol
    pub(crate) fn free_cap(c: &Counters) -> Capacity {
        Capacity {
            slots: NUM_WORKERS - c.workers_reserved,
            budget: 100 - c.cpu_reserved.min(100),
        }
    }

    // e = nothing waiting, z = producer is done.
    // ALSO stop when every job that came in is finished. jobs come nonstop so that
    // means we are done. this way it never gets stuck at the end!!

    //New fix now producer is taken ito account for that stopping signaling the manager
    pub(crate) fn should_stop(_c: &Counters, e: bool, z: bool) -> bool {
        e && z
    }

    // every worker grabs the next job and runs it. while let is shorter than a loop
    // and the lock is only held for like a nanosecond while it grabs the job
        pub(crate) fn run_worker(
        w: usize,
        rx: Arc<Mutex<mpsc::Receiver<WaitingTask>>>,
        p: Arc<Pool>,
    ) -> Vec<TaskRecord> {
        let mut v = Vec::new();
        loop {
            // Lock only to take one job; the guard is dropped at the end of this
            // statement, so other workers can take jobs while this one runs.
            let Ok(x) = rx.lock().unwrap().recv() else { break };
            let t = x.task;
            let a = p.start_task(w, &t);
            t.run();
            let b = p.finish_task(w, &t);
            v.push(TaskRecord {
                id: t.id,
                kind: t.kind,
                worker_id: w,
                cpu_cost: t.cpu_cost,
                requested_duration_ms: t.duration_ms,
                arrival: x.arrived_at,
                start: a - p.origin(),
                finish: b - p.origin(),
            });
        }
        v
    }
}
