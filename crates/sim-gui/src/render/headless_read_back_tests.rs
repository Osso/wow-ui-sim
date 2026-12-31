//! The wait for a screenshot's GPU read-back (issue #94). The first four tests
//! need no GPU: they give the wait its poll results and map callbacks.

use std::sync::mpsc::channel;

use wgpu::{BufferAsyncError, PollError, PollStatus};

use super::{lock_gpu_device_lifetime, map_read_back_buffer, wait_for_mapping};

#[test]
fn a_wait_that_times_out_continues_until_the_picture_is_mapped() {
    let (sender, mapping) = channel();
    let mut polls = 0;
    let waited = wait_for_mapping(
        || {
            polls += 1;
            if polls < 4 {
                return Err(PollError::Timeout);
            }
            sender.send(Ok(())).expect("receiver is alive");
            Ok(PollStatus::WaitSucceeded)
        },
        &mapping,
    );
    assert_eq!(waited, Ok(()));
    assert_eq!(polls, 4);
}

#[test]
fn a_finished_wait_without_a_map_result_is_an_error() {
    let (_sender, mapping) = channel();
    let error = wait_for_mapping(|| Ok(PollStatus::QueueEmpty), &mapping)
        .expect_err("no picture can arrive after the GPU work ended");
    assert!(error.contains("without a picture"), "{error}");
}

#[test]
fn a_failed_mapping_is_an_error() {
    let (sender, mapping) = channel();
    sender
        .send(Err(BufferAsyncError))
        .expect("receiver is alive");
    let error = wait_for_mapping(|| Ok(PollStatus::WaitSucceeded), &mapping)
        .expect_err("the map callback reported a failure");
    assert!(error.starts_with("Failed to map the picture"), "{error}");
}

#[test]
fn a_panic_of_the_poll_is_an_error() {
    let (_sender, mapping) = channel();
    // wgpu formats its message at run time, so the payload is a `String`.
    let cause = String::from("Parent device is lost");
    let error = wait_for_mapping(|| panic!("{cause}"), &mapping)
        .expect_err("wgpu panics in poll when the device fails");
    assert_eq!(error, "GPU device failed: Parent device is lost");
}

#[test]
fn a_destroyed_device_is_reported_as_an_error() {
    let _gpu = lock_gpu_device_lifetime();
    let Ok((device, _queue)) = super::create_headless_device() else {
        eprintln!("Skipping destroyed device test: no GPU adapter available");
        return;
    };
    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("Destroyed device read back"),
        size: 256,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    device.destroy();
    let error = map_read_back_buffer(&device, &buffer)
        .expect_err("a destroyed device cannot map the picture");
    assert!(error.starts_with("Failed to map the picture"), "{error}");
}
