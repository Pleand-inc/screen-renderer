use std::num::NonZeroUsize;
use std::thread;

pub fn in_batches<Item: Sync, Done: Send, Failure: Send>(
    threads: NonZeroUsize,
    items: &[Item],
    work: impl Fn(&Item) -> Result<Done, Failure> + Sync,
) -> thread::Result<Result<Vec<Done>, Failure>> {
    let threads = threads.get();
    thread::scope(|scope| {
        let work = &work;
        let lanes = (0..threads).map(|lane| {
            scope.spawn(move || {
                let items = items.iter().skip(lane).step_by(threads);
                items.map(work).collect::<Result<Vec<_>, _>>()
            })
        });
        let mut done = Vec::new();
        for lane in lanes.collect::<Vec<_>>() {
            match lane.join()? {
                Ok(of_the_lane) => done.extend(of_the_lane),
                Err(failure) => return Ok(Err(failure)),
            }
        }
        Ok(Ok(done))
    })
}
