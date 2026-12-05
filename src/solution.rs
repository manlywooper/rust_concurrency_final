use std::collections::VecDeque;
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;

use crate::client::policy::{Capacity, Policy, WaitingTask};
use crate::client::recording::{Counters, TaskRecord};
use crate::client::workload::{CPU_BUDGET, NUM_WORKERS, Task};
use crate::engine::Pool;

// my job manager!! first come first served, like the line at the store. this isn't good lol... i'm kidding
// so jobs are checked in order, but smaller jobs can move ahead if they fit the available resources.
#[derive(Default)]
pub(crate) struct Solution {
    q: VecDeque<WaitingTask>,
}

impl Policy for Solution {
    fn push(&mut self, j: WaitingTask) {
        self.q.push_back(j); // new jobs go to the back of the line
    }

    fn pop(&mut self, f: Capacity, _t: Duration) -> Option<WaitingTask> {
        // find the first job in the queue that fits the available resources.
        let index = self.q.iter().position(|job| f.fits(job))?;

        self.q.remove(index)
}

    fn len(&self) -> usize {
        self.q.len()
    }
}

// the engine was missing some stuff so i put it all here, way easier to find :)
impl Solution {
    // A job has been dispatched to a worker.
    // reserve its worker slot and CPU budget immediately.
    pub(crate) fn on_dispatch(c: &mut Counters, t: &Task) {
        c.workers_reserved += 1;
        c.cpu_reserved += t.cpu_cost;
        c.dispatched += 1;

        if c.workers_reserved > c.peak_workers {
            c.peak_workers = c.workers_reserved;
        }

        if c.cpu_reserved > c.peak_cpu {
            c.peak_cpu = c.cpu_reserved;
        }
    }
    // the worker has actually started executing the job.
    // we only update the started counter here because resources were already reserved during dispatch.
    pub(crate) fn on_start(c: &mut Counters, _t: &Task) {
        c.started += 1;
    }

    pub(crate) fn free_cap(c: &Counters) -> Capacity {
        Capacity {
            slots: NUM_WORKERS - c.workers_reserved,
            budget: CPU_BUDGET - c.cpu_reserved,
        }
    }

    pub(crate) fn should_stop(_c: &Counters, queue_empty: bool, arrivals_closed: bool) -> bool {
        queue_empty && arrivals_closed
    }

    pub(crate) fn run_worker(
        w: usize,
        rx: Arc<Mutex<mpsc::Receiver<WaitingTask>>>,
        p: Arc<Pool>,
    ) -> Vec<TaskRecord> {
        let mut v = Vec::new();

        loop {
            let received = {
                let receiver = rx.lock().unwrap();
                receiver.recv()
            };

            let Ok(x) = received else {
                break;
            };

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
